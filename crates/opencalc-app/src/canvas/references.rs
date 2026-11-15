//! Draft view's reference marks: with something selected, an outline on the blocks it
//! reads from (solid, teal) and on the blocks that read from it (dashed, violet). A
//! block that is off the screen, often on another page, gets a chip at the top or bottom
//! edge instead, and clicking the chip scrolls to it.
//!
//! The marks come from the evaluator's own rule for which definition a name reads, so
//! they show what is calculated. Nothing is drawn when nothing is selected.

use eframe::egui::{
    pos2, Align2, Color32, CursorIcon, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui,
    Vec2,
};
use opencalc_core::document::{Region, RegionId, RegionKind};
use opencalc_core::eval::References;

use super::adapt::{rect_of, Sizes};
use super::page::page_at;
use super::view::CanvasView;
use super::Env;
use crate::icons;
use crate::theme::type_size;

/// Blocks the selection reads from.
const SOURCE: Color32 = Color32::from_rgb(0, 136, 120);
/// Blocks that read from the selection.
const USER: Color32 = Color32::from_rgb(138, 84, 200);
/// The most chips shown at one edge; the rest are counted.
const MAX_CHIPS: usize = 4;
/// The longest a chip's name of a block is, in characters.
const NAME_CHARS: usize = 24;
const CHIP_HEIGHT: f32 = 22.0;
const CHIP_GAP: f32 = 4.0;

/// How a block relates to the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The selection reads from it.
    Source,
    /// It reads from the selection.
    User,
}

impl Role {
    fn colour(self) -> Color32 {
        match self {
            Role::Source => SOURCE,
            Role::User => USER,
        }
    }

    fn tag(self) -> &'static str {
        match self {
            Role::Source => "source",
            Role::User => "uses this",
        }
    }
}

/// The blocks related to `selection`, each once, a source before a user. The selection
/// itself is left out.
pub fn related(refs: &References, selection: &[RegionId]) -> Vec<(RegionId, Role)> {
    let mut out: Vec<(RegionId, Role)> = Vec::new();
    for role in [Role::Source, Role::User] {
        for id in selection {
            let list = match role {
                Role::Source => refs.sources(*id),
                Role::User => refs.users(*id),
            };
            for other in list {
                if !selection.contains(other) && !out.iter().any(|(o, _)| o == other) {
                    out.push((*other, role));
                }
            }
        }
    }
    out
}

/// A few words that name a block: its label, else what it holds.
pub fn summary(r: &Region) -> String {
    let said = if r.label.trim().is_empty() {
        match &r.kind {
            RegionKind::Math(m) => m.source().lines().next().unwrap_or("").to_owned(),
            RegionKind::Text { text } => text.lines().next().unwrap_or("").to_owned(),
            RegionKind::Area { title } => title.clone(),
            RegionKind::Plot(_) => "Plot".to_owned(),
            RegionKind::Table(_) => "Table".to_owned(),
            RegionKind::Picture(_) => "Picture".to_owned(),
            RegionKind::Shape(_) => "Shape".to_owned(),
        }
    } else {
        r.label.clone()
    };
    let said = said.trim();
    if said.chars().count() > NAME_CHARS {
        let cut: String = said.chars().take(NAME_CHARS - 1).collect();
        format!("{cut}\u{2026}")
    } else {
        said.to_owned()
    }
}

/// A chip on the screen: where it is, and the block it takes you to.
pub struct Chip {
    pub rect: Rect,
    pub target: RegionId,
}

/// Draw the marks for the selection and return the chips, for the pointer logic.
pub fn show(
    ui: &Ui,
    painter: &Painter,
    env: &Env,
    regions: &[Region],
    scene: (&CanvasView, Pos2, Rect),
    st: &super::CanvasUi,
    pages: usize,
) -> Vec<Chip> {
    let (view, origin, viewport) = scene;
    let (sizes, selection) = (&st.sizes, st.selection.as_slice());
    let Some(refs) = env.refs.filter(|_| !selection.is_empty()) else {
        return Vec::new();
    };
    let mut above: Vec<(RegionId, Role)> = Vec::new();
    let mut below: Vec<(RegionId, Role)> = Vec::new();
    let found = related(refs, selection);
    let label_them = found.len() <= 6;
    for (id, role) in found {
        let Some(r) = regions.iter().find(|r| r.id == id) else {
            continue;
        };
        let screen = view.rect_to_screen(rect_of(r, sizes), origin);
        if screen.intersects(viewport) {
            outline(painter, screen, role, label_them);
        } else if screen.max.y < viewport.top() {
            above.push((id, role));
        } else if screen.min.y > viewport.bottom() {
            below.push((id, role));
        }
    }
    let mut chips = Vec::new();
    for (list, up) in [(above, true), (below, false)] {
        chips_at_edge(
            ui, painter, env, regions, &list, up, viewport, pages, &mut chips,
        );
    }
    chips
}

fn outline(painter: &Painter, screen: Rect, role: Role, label: bool) {
    let rect = screen.expand(3.0);
    let stroke = Stroke::new(1.5_f32, role.colour());
    match role {
        Role::Source => {
            painter.rect_stroke(rect, 3.0, stroke, StrokeKind::Outside);
        }
        Role::User => {
            let corners = [
                rect.left_top(),
                rect.right_top(),
                rect.right_bottom(),
                rect.left_bottom(),
                rect.left_top(),
            ];
            painter.extend(Shape::dashed_line(&corners, stroke, 5.0, 3.0));
        }
    }
    if label {
        painter.text(
            pos2(rect.left(), rect.bottom() + 1.0),
            Align2::LEFT_TOP,
            role.tag(),
            FontId::proportional(type_size::SMALL),
            role.colour(),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn chips_at_edge(
    ui: &Ui,
    painter: &Painter,
    env: &Env,
    regions: &[Region],
    list: &[(RegionId, Role)],
    up: bool,
    viewport: Rect,
    pages: usize,
    out: &mut Vec<Chip>,
) {
    let font = FontId::proportional(type_size::SMALL);
    for (n, (id, role)) in list.iter().take(MAX_CHIPS).enumerate() {
        let Some(r) = regions.iter().find(|r| r.id == *id) else {
            continue;
        };
        let page = page_at(&env.page, r.pos.y, pages) + 1;
        let arrow = if up {
            icons::ARROW_UP
        } else {
            icons::ARROW_DOWN
        };
        let text = format!("{arrow} {} \u{b7} p.{page}", summary(r));
        let width = ui
            .painter()
            .layout_no_wrap(text.clone(), font.clone(), env.theme.text)
            .size()
            .x
            + 16.0;
        let step = (CHIP_HEIGHT + CHIP_GAP) * n as f32;
        let top = if up {
            viewport.top() + 8.0 + step
        } else {
            viewport.bottom() - 8.0 - CHIP_HEIGHT - step
        };
        let rect = Rect::from_min_size(
            pos2(viewport.right() - 14.0 - width, top),
            Vec2::new(width, CHIP_HEIGHT),
        );
        painter.rect_filled(rect, 11.0, env.theme.raised);
        painter.rect_stroke(
            rect,
            11.0,
            Stroke::new(1.5_f32, role.colour()),
            StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            font.clone(),
            env.theme.text,
        );
        out.push(Chip { rect, target: *id });
    }
    if list.len() > MAX_CHIPS {
        let step = (CHIP_HEIGHT + CHIP_GAP) * MAX_CHIPS as f32;
        let y = if up {
            viewport.top() + 8.0 + step
        } else {
            viewport.bottom() - 8.0 - CHIP_HEIGHT - step
        };
        painter.text(
            pos2(viewport.right() - 18.0, y + CHIP_HEIGHT / 2.0),
            Align2::RIGHT_CENTER,
            format!("+{} more", list.len() - MAX_CHIPS),
            font,
            env.theme.text_weak,
        );
    }
}

/// The chip under the pointer, if any.
pub fn chip_at(chips: &[Chip], pos: Option<Pos2>) -> Option<&Chip> {
    let pos = pos?;
    chips.iter().find(|c| c.rect.contains(pos))
}

/// Make a hovered chip act like a button: the hand cursor, and a click that scrolls the
/// view so its block is a little way down the window. True when the pointer is on a chip,
/// so the canvas leaves the click alone.
pub fn click(
    ui: &Ui,
    chips: &[Chip],
    regions: &[Region],
    sizes: &Sizes,
    view: &mut CanvasView,
    viewport: Rect,
) -> bool {
    let pos = ui.input(|i| i.pointer.hover_pos());
    let Some(chip) = chip_at(chips, pos) else {
        return false;
    };
    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    if ui.input(|i| i.pointer.primary_clicked()) {
        if let Some(r) = regions.iter().find(|r| r.id == chip.target) {
            let top = rect_of(r, sizes).min.y;
            view.offset.y = viewport.height() * 0.3 - top * view.zoom;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencalc_core::document::{Point, Worksheet};
    use opencalc_core::edit::Edit;

    fn sheet(sources: &[&str]) -> (Worksheet, Vec<RegionId>) {
        let mut w = Worksheet::new("t");
        let mut ids = Vec::new();
        for (n, src) in sources.iter().enumerate() {
            let r = w.new_region(RegionKind::math(src), Point::new(0.0, n as f32 * 40.0));
            ids.push(r.id);
            w.apply(Edit::InsertRegions {
                regions: vec![(n, r)],
            })
            .unwrap();
        }
        (w, ids)
    }

    #[test]
    fn what_a_block_reads_from_and_what_reads_from_it_are_told_apart() {
        let (w, id) = sheet(&["F := 10 kN", "A := 2 m^2", "s := F / A", "t := s * 2"]);
        let r = w.references();
        assert_eq!(
            related(&r, &[id[2]]),
            [
                (id[0], Role::Source),
                (id[1], Role::Source),
                (id[3], Role::User)
            ]
        );
        assert!(related(&r, &[]).is_empty());
    }

    #[test]
    fn a_selected_block_is_not_marked_as_related_to_the_selection() {
        let (w, id) = sheet(&["F := 10 kN", "s := F * 2"]);
        let r = w.references();
        assert!(related(&r, &[id[0], id[1]]).is_empty());
    }

    #[test]
    fn a_block_is_named_by_its_label_or_a_short_form_of_what_it_holds() {
        let (w, id) = sheet(&["F := 10 kN", "a_very_long_name := 1 + 2 + 3 + 4 + 5 + 6"]);
        assert_eq!(summary(w.region(id[0]).unwrap()), "F := 10 kN");
        let long = summary(w.region(id[1]).unwrap());
        assert_eq!(long.chars().count(), NAME_CHARS);
        assert!(long.ends_with('\u{2026}'));
        let mut r = w.region(id[0]).unwrap().clone();
        r.label = "Load".into();
        assert_eq!(summary(&r), "Load");
    }

    #[test]
    fn only_a_chip_under_the_pointer_is_hit() {
        let chip = Chip {
            rect: Rect::from_min_size(pos2(10.0, 10.0), Vec2::new(50.0, 20.0)),
            target: RegionId(1),
        };
        let chips = [chip];
        assert!(chip_at(&chips, Some(pos2(20.0, 20.0))).is_some());
        assert!(chip_at(&chips, Some(pos2(70.0, 20.0))).is_none());
        assert!(chip_at(&chips, None).is_none());
    }
}

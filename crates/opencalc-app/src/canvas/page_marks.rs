//! What Draft view says about the page: a number under each page, and an outline on a
//! block that has something to say, with the words in a tooltip so that the page stays
//! clear. A block has something to say when print would cut or move it (it crosses a page
//! edge or lies outside the margins), when its name is defined more than once, when it
//! evaluates a name nothing defines, or when it is related to the selection.
//!
//! Pure geometry is separate from painting so it is tested without a window.

use std::collections::HashMap;

use eframe::egui::{Align2, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
use opencalc_core::document::{page_of, PageSetup, Region, RegionId};

use super::adapt::{rect_of, Sizes};
use super::page::{margin_box, page_rect, GAP};
use super::references::Role;
use super::result;
use super::view::CanvasView;
use super::Env;
use crate::theme::type_size;

/// Below this many screen pixels the gap is too thin to hold a label.
const LABEL_ROOM: f32 = 14.0;

/// True when `rect` (document space) lies across the gap between two pages: partly
/// on one page and partly past its bottom edge, or wholly in the gap. Export cuts such
/// a region at the page edge, so what is printed differs from what is shown.
pub fn crosses_page_edge(setup: &PageSetup, rect: Rect, pages: usize) -> bool {
    (0..pages).any(|k| {
        let bottom = page_rect(setup, k).max.y;
        rect.max.y > bottom && rect.min.y < bottom + GAP
    })
}

/// True when `rect` lies on one page but not inside its margins, so print would put it
/// in the margin (where a printer may cut it off) rather than the text area. A block that
/// crosses a page edge is not also reported here: that note says more.
pub fn outside_margins(setup: &PageSetup, rect: Rect, pages: usize) -> bool {
    if crosses_page_edge(setup, rect, pages) {
        return false;
    }
    // Half a unit of slack, so a block snapped to the margin is not reported for rounding.
    let page = page_rect(setup, page_of(setup, rect.min.y, pages));
    let inner = margin_box(page, setup.margin()).expand(0.5);
    !inner.contains_rect(rect)
}

/// What the page says about one block's place on it.
pub fn notes(setup: &PageSetup, rect: Rect, pages: usize) -> Vec<String> {
    let mut out = Vec::new();
    if crosses_page_edge(setup, rect, pages) {
        out.push("Crosses a page edge: print would cut it in two".to_owned());
    } else if outside_margins(setup, rect, pages) {
        out.push("Outside the page margins".to_owned());
    }
    out
}

/// What the block's own content says: a name defined again, or evaluated with nothing
/// defining it. These are warnings; the rest is about where the block sits.
pub fn warnings(env: &Env, r: &Region) -> Vec<String> {
    let mut out = Vec::new();
    if let Some((name, used)) = result::redefined(&env.output.warnings, r.id) {
        out.push(if used {
            format!("'{name}' is defined more than once: this is the last, so it is the one used")
        } else {
            format!("'{name}' is defined more than once: this one is not used, the last one is")
        });
    }
    if let Some(name) = result::undefined_evaluation(&env.output.warnings, r.id) {
        out.push(format!(
            "'{name}' is not defined, so this only calculates the value: use := to define it"
        ));
    }
    out
}

/// What a block's relation to the selection says, for its tooltip.
pub fn role_note(role: Role) -> &'static str {
    match role {
        Role::Source => "The selected block reads from this one",
        Role::User => "This reads from the selected block",
    }
}

/// The draft view's notes: a number under each page, and an outline on each block that has
/// something to say, with the words in a tooltip. Render view has neither: it is what the
/// export prints.
pub fn paint(
    ui: &Ui,
    painter: &Painter,
    env: &Env,
    (regions, sizes): (&[Region], &Sizes),
    (view, origin): (&CanvasView, Pos2),
    pages: usize,
    roles: &HashMap<RegionId, Role>,
) {
    paint_numbers(painter, view, origin, &env.page, pages, env.theme.text_weak);
    for r in regions {
        let doc_rect = rect_of(r, sizes);
        let mut said = notes(&env.page, doc_rect, pages);
        said.extend(warnings(env, r));
        let screen = view.rect_to_screen(doc_rect, origin);
        if !said.is_empty() {
            let edge = Stroke::new(1.5_f32, env.theme.warning);
            painter.rect_stroke(screen.expand(2.0), 2.0, edge, StrokeKind::Outside);
        }
        said.extend(roles.get(&r.id).map(|role| role_note(*role).to_owned()));
        if !said.is_empty() {
            let id = ui.id().with(("block-notes", r.id));
            ui.interact(screen.expand(2.0), id, Sense::hover())
                .on_hover_ui(|ui| {
                    for note in &said {
                        ui.label(note);
                    }
                });
        }
    }
}

/// "Page 2" in the gap below each page, so a page can be named without counting.
pub fn paint_numbers(
    painter: &Painter,
    view: &CanvasView,
    origin: Pos2,
    setup: &PageSetup,
    pages: usize,
    colour: eframe::egui::Color32,
) {
    if GAP * view.zoom < LABEL_ROOM {
        return;
    }
    for k in 0..pages {
        let screen = view.rect_to_screen(page_rect(setup, k), origin);
        painter.text(
            Pos2::new(screen.right(), screen.bottom() + 2.0),
            Align2::RIGHT_TOP,
            page_label(k),
            FontId::proportional(type_size::SMALL),
            colour,
        );
    }
}

/// "Page 3": page `k` counting from 0.
pub fn page_label(k: usize) -> String {
    format!("Page {}", k + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Vec2;

    fn setup() -> PageSetup {
        PageSetup::default()
    }

    fn at(y0: f32, y1: f32) -> Rect {
        Rect::from_min_max(Pos2::new(10.0, y0), Pos2::new(60.0, y1))
    }

    #[test]
    fn a_region_inside_one_page_does_not_cross() {
        let (_, h) = setup().size();
        assert!(!crosses_page_edge(&setup(), at(10.0, 60.0), 1));
        // Resting exactly on the bottom edge is still inside the page.
        assert!(!crosses_page_edge(&setup(), at(h - 40.0, h), 2));
    }

    #[test]
    fn a_region_over_the_bottom_edge_crosses() {
        let (_, h) = setup().size();
        assert!(crosses_page_edge(&setup(), at(h - 10.0, h + 10.0), 2));
    }

    #[test]
    fn a_region_in_the_gap_crosses() {
        let (_, h) = setup().size();
        assert!(crosses_page_edge(&setup(), at(h + 2.0, h + 12.0), 2));
    }

    #[test]
    fn a_region_that_starts_on_the_next_page_does_not_cross() {
        let (_, h) = setup().size();
        assert!(!crosses_page_edge(&setup(), at(h + GAP, h + GAP + 40.0), 2));
        // A region that spans a whole page and its gap crosses at both edges.
        assert!(crosses_page_edge(&setup(), at(h - 5.0, h + GAP + 5.0), 2));
    }

    #[test]
    fn the_label_counts_from_one() {
        assert_eq!(page_label(0), "Page 1");
        assert_eq!(page_label(2), "Page 3");
    }

    #[test]
    fn a_block_in_the_margin_is_outside_it_and_one_in_the_text_area_is_not() {
        let m = setup().margin();
        let (w, h) = setup().size();
        let inside = Rect::from_min_size(Pos2::new(m, m), Vec2::new(100.0, 30.0));
        assert!(!outside_margins(&setup(), inside, 1), "on the margin is in");
        let left = inside.translate(Vec2::new(-10.0, 0.0));
        assert!(outside_margins(&setup(), left, 1));
        let right = Rect::from_min_size(Pos2::new(w - m - 50.0, m), Vec2::new(100.0, 30.0));
        assert!(outside_margins(&setup(), right, 1));
        let top = inside.translate(Vec2::new(0.0, -m + 5.0));
        assert!(outside_margins(&setup(), top, 1));
        let foot = Rect::from_min_size(Pos2::new(m, h - m - 10.0), Vec2::new(100.0, 30.0));
        assert!(outside_margins(&setup(), foot, 1));
    }

    #[test]
    fn the_margins_of_a_later_page_are_that_pages_own() {
        let m = setup().margin();
        let stride = setup().size().1 + GAP;
        let inside = Rect::from_min_size(Pos2::new(m, stride + m), Vec2::new(100.0, 30.0));
        assert!(!outside_margins(&setup(), inside, 2));
        let above = inside.translate(Vec2::new(0.0, -5.0));
        assert!(outside_margins(&setup(), above, 2));
    }

    #[test]
    fn crossing_a_page_edge_is_said_once_and_not_as_a_margin_too() {
        let (_, h) = setup().size();
        let m = setup().margin();
        let across = Rect::from_min_size(Pos2::new(m, h - 10.0), Vec2::new(100.0, 40.0));
        assert!(!outside_margins(&setup(), across, 2));
        assert_eq!(
            notes(&setup(), across, 2),
            vec!["Crosses a page edge: print would cut it in two".to_owned()]
        );
    }

    #[test]
    fn a_zoom_too_small_for_labels_draws_none() {
        // The gap is 24 units; at 40% it is under 10 pixels.
        let view = CanvasView {
            zoom: 0.4,
            offset: Vec2::ZERO,
        };
        assert!(GAP * view.zoom < LABEL_ROOM);
    }
}

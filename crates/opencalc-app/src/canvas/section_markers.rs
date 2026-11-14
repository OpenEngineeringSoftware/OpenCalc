//! Section break markers: a tab in the gap above the page a section starts on. Click
//! one to select it (its settings open in the Properties panel), drag it to another
//! page, press Delete to remove it.

use eframe::egui::{Align2, FontId, Key, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};
use opencalc_core::document::Section;
use opencalc_core::edit::Edit;

use super::page::{break_strip, page_at};
use super::view::CanvasView;
use super::{CanvasCmd, CanvasUi, Env};
use crate::theme::type_size;

/// Below this many screen pixels the tab is too thin to hold text.
const TEXT_ROOM: f32 = 12.0;
/// How much of the page width the tab takes, from the left edge.
const TAB_SHARE: f32 = 0.6;

/// What a marker says.
pub fn caption(s: &Section) -> String {
    if s.name.is_empty() {
        "Section break".to_owned()
    } else {
        format!("Section: {}", s.name)
    }
}

/// Where `sections[i]` ends up in the list after it moves to `start`: the list is kept
/// in page order.
pub fn index_after_move(sections: &[Section], i: usize, start: usize) -> usize {
    sections
        .iter()
        .enumerate()
        .filter(|(n, s)| *n != i && s.start_page < start)
        .count()
}

/// The page the pointer is over. In draft view that is the page whose slice, or break
/// line above it, the pointer is in.
fn target_page(view: &CanvasView, env: &Env, p: Pos2, origin: Pos2, pages: usize) -> usize {
    match &view.flow {
        Some(f) => f.page_at_flat(view.screen_to_flat(p, origin).y),
        None => page_at(&env.page, view.screen_to_doc(p, origin).y, pages),
    }
}

/// The markers: draw each, and handle clicking, dragging and Delete. `canvas` is the
/// page's own response, so a click on blank page lets the selection go.
pub fn show(
    ui: &mut Ui,
    canvas: &Response,
    (env, view, origin): (&Env, &CanvasView, Pos2),
    st: &mut CanvasUi,
    pages: usize,
    cmds: &mut Vec<CanvasCmd>,
) {
    let list = env.sections;
    let mut hit = false;
    for (i, s) in list.iter().enumerate() {
        // The tab sits in the strip above the page: the gap in page view, the break
        // line in draft view.
        let strip = break_strip(view, &env.page, origin, s.start_page);
        let bar = Rect::from_min_max(
            strip.min,
            Pos2::new(strip.left() + strip.width() * TAB_SHARE, strip.bottom()),
        );
        if !bar.intersects(ui.clip_rect()) {
            continue;
        }
        let r = ui.interact(
            bar,
            ui.id().with(("section-marker", i)),
            Sense::click_and_drag(),
        );
        if r.clicked() || r.drag_started() {
            st.section = Some(i);
            st.selection.clear();
            hit = true;
        }
        if r.dragged() {
            if let Some(p) = r.interact_pointer_pos() {
                let target = target_page(view, env, p, origin, pages).max(1);
                if target != s.start_page && !list.iter().any(|o| o.start_page == target) {
                    let mut next = list.to_vec();
                    next[i].start_page = target;
                    st.section = Some(index_after_move(list, i, target));
                    cmds.push(CanvasCmd::Edit(Edit::SetSections(next)));
                }
            }
        }
        if r.drag_stopped() {
            cmds.push(CanvasCmd::Seal);
        }
        if r.hovered() || r.dragged() {
            ui.ctx().set_cursor_icon(eframe::egui::CursorIcon::Grab);
        }
        let painter = ui.painter();
        let selected = st.section == Some(i);
        // The tab sits on the dark desk in page view and on the paper in draft view:
        // take the colours of whichever it is on.
        let theme = if env.draft { env.paper } else { env.theme };
        painter.rect_filled(
            bar,
            2.0,
            theme
                .selection
                .gamma_multiply(if selected { 0.45 } else { 0.22 }),
        );
        if selected {
            painter.rect_stroke(
                bar,
                2.0,
                Stroke::new(1.5_f32, theme.selection),
                StrokeKind::Inside,
            );
        }
        if bar.height() >= TEXT_ROOM {
            painter.text(
                bar.left_center() + eframe::egui::Vec2::new(6.0, 0.0),
                Align2::LEFT_CENTER,
                caption(s),
                FontId::proportional(type_size::SMALL),
                theme.text,
            );
        }
    }
    if canvas.clicked() && !hit {
        st.section = None;
    }
    if !st.selection.is_empty() {
        st.section = None;
    }
    let delete = ui.input(|i| i.key_pressed(Key::Delete)) && !ui.ctx().wants_keyboard_input();
    if let (Some(n), true) = (st.section, delete) {
        if n < list.len() {
            let mut next = list.to_vec();
            next.remove(n);
            cmds.push(CanvasCmd::Edit(Edit::SetSections(next)));
            cmds.push(CanvasCmd::Seal);
        }
        st.section = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unnamed_break_says_so() {
        assert_eq!(caption(&Section::new("", 2)), "Section break");
        assert_eq!(caption(&Section::new("Annex", 2)), "Section: Annex");
    }

    #[test]
    fn a_moved_break_keeps_its_place_in_the_order() {
        let list = [
            Section::new("a", 1),
            Section::new("b", 3),
            Section::new("c", 5),
        ];
        assert_eq!(index_after_move(&list, 0, 4), 1, "a moves past b");
        assert_eq!(index_after_move(&list, 2, 2), 1, "c moves between a and b");
        assert_eq!(index_after_move(&list, 1, 3), 1, "b stays");
    }
}

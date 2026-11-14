//! Section break markers: a blue line where one page ends and the next begins, with its
//! name under it. Click it to select it (its settings open in the Properties panel),
//! drag it up or down between the blocks to change what is on each side of it, press
//! Delete to remove it.
//!
//! The same line is drawn in page view (across the gap between the pages) and in draft
//! view (across the break). A drag shows a line following the pointer and tints the
//! blocks that will change sides; the blocks move when the pointer is let go, as one
//! undo step.

use eframe::egui::{
    Align2, Color32, CursorIcon, FontId, Key, Painter, Pos2, Rect, Response, Sense, Stroke, Ui,
};
use opencalc_core::document::{Region, Section};
use opencalc_core::edit::Edit;

use super::adapt::rect_of;
use super::page::break_strip;
use super::view::CanvasView;
use super::{CanvasCmd, CanvasUi, Env};
use crate::app::section_break::{page_of, plan_move};

/// The caption under the line: its size, and the room it needs below the line.
pub const CAPTION_SIZE: f32 = 10.0;
const CAPTION_ROOM: f32 = 10.0;

/// What a marker says.
pub fn caption(s: &Section) -> String {
    if s.name.is_empty() {
        "Section break".to_owned()
    } else {
        format!("Section: {}", s.name)
    }
}

/// Where the line goes in the strip it is drawn in: a little above the middle, with the
/// words under it.
pub fn line_y(strip: Rect) -> f32 {
    strip.top() + strip.height() * 0.4
}

/// The colours of whatever the strip lies on: the dark desk between the pages in page
/// view, the paper in draft view.
fn colours<'a>(env: &'a Env) -> &'a crate::theme::Theme {
    if env.draft {
        env.paper
    } else {
        env.theme
    }
}

/// A blue line across the strip, and what the break is called under it.
fn paint_line(painter: &Painter, env: &Env, strip: Rect, s: &Section, selected: bool) {
    let theme = colours(env);
    if selected {
        painter.rect_filled(strip, 0.0, theme.selection.gamma_multiply(0.14));
    }
    let y = line_y(strip);
    let width: f32 = if selected { 3.0 } else { 2.0 };
    painter.hline(strip.x_range(), y, Stroke::new(width, theme.selection));
    if strip.bottom() - y >= CAPTION_ROOM {
        painter.text(
            Pos2::new(strip.left() + 4.0, y + 2.0),
            Align2::LEFT_TOP,
            caption(s),
            FontId::proportional(CAPTION_SIZE),
            theme.text,
        );
    }
}

/// While a break is dragged: a dashed line at the pointer, and the blocks that will
/// change sides tinted.
fn paint_drag(
    painter: &Painter,
    (env, view, origin): (&Env, &CanvasView, Pos2),
    regions: &[Region],
    st: &CanvasUi,
    strip: Rect,
    pointer_y: f32,
    start_page: usize,
) {
    let theme = colours(env);
    let moves = plan_move(
        &env.page,
        regions,
        &st.sizes,
        start_page,
        pointer_y,
        st.grid.step(),
    );
    // Tint the blocks that change page, not the ones that only shift to make room.
    for (id, to) in &moves {
        let Some(r) = regions.iter().find(|r| r.id == *id) else {
            continue;
        };
        if page_of(&env.page, r.pos.y) != page_of(&env.page, to.y) {
            let screen = view.rect_to_screen(rect_of(r, &st.sizes), origin);
            painter.rect_filled(screen, 2.0, theme.selection.gamma_multiply(0.2));
        }
    }
    let y = view.doc_to_screen(Pos2::new(0.0, pointer_y), origin).y;
    let line = Stroke::new(2.0_f32, theme.selection.gamma_multiply(0.9));
    let ends = [Pos2::new(strip.left(), y), Pos2::new(strip.right(), y)];
    painter.extend(eframe::egui::Shape::dashed_line(&ends, line, 6.0, 4.0));
    if moves.is_empty() {
        // Nothing would change sides here: the line says so by being faint.
        painter.hline(
            strip.x_range(),
            y,
            Stroke::new(2.0_f32, Color32::from_black_alpha(40)),
        );
    }
}

/// The markers: draw each, and handle clicking, dragging and Delete. `canvas` is the
/// page's own response, so a click on blank page lets the selection go.
pub fn show(
    ui: &mut Ui,
    canvas: &Response,
    scene: (&Env, &CanvasView, Pos2),
    regions: &[Region],
    st: &mut CanvasUi,
    cmds: &mut Vec<CanvasCmd>,
) {
    let (env, view, origin) = scene;
    let list = env.sections;
    let mut hit = false;
    let mut dragging: Option<(Rect, usize)> = None;
    for (i, s) in list.iter().enumerate() {
        // The strip above the page: the gap in page view, the break line in draft view.
        let strip = break_strip(view, &env.page, origin, s.start_page);
        if !strip.intersects(ui.clip_rect()) {
            continue;
        }
        let r = ui.interact(
            strip,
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
                st.break_drag = Some(view.screen_to_doc(p, origin).y);
                dragging = Some((strip, s.start_page));
            }
        }
        if r.drag_stopped() {
            if let Some(y) = st.break_drag.take() {
                let moves = plan_move(
                    &env.page,
                    regions,
                    &st.sizes,
                    s.start_page,
                    y,
                    st.grid.step(),
                );
                if !moves.is_empty() {
                    cmds.push(CanvasCmd::Edit(Edit::ShiftRegions { moves }));
                }
                cmds.push(CanvasCmd::Seal);
            }
        }
        if r.hovered() || r.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }
        paint_line(ui.painter(), env, strip, s, st.section == Some(i));
    }
    if let (Some((strip, page)), Some(y)) = (dragging, st.break_drag) {
        paint_drag(ui.painter(), scene, regions, st, strip, y, page);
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
    fn the_line_is_in_the_upper_middle_of_the_strip_with_room_under_it_for_the_words() {
        use eframe::egui::pos2;
        let strip = Rect::from_min_max(pos2(0.0, 100.0), pos2(800.0, 124.0));
        let y = line_y(strip);
        assert!(y > strip.top() + 5.0 && y < strip.center().y, "{y}");
        assert!(
            strip.bottom() - y >= CAPTION_ROOM,
            "the caption fits under the line"
        );
    }

    #[test]
    fn an_unnamed_break_says_so() {
        assert_eq!(caption(&Section::new("", 2)), "Section break");
        assert_eq!(caption(&Section::new("Annex", 2)), "Section: Annex");
    }
}

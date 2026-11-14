//! Section break markers: a blue line where a break is, with its name under it. Click it
//! to select it (its settings open in the Properties panel), drag it up or down to
//! change what is on each side of it, press Delete to remove it.
//!
//! The line is drawn on the page where the break was put (page view), or across the
//! break between the pages (draft view). Nothing is drawn in the gap between pages.
//! While it is dragged the line follows the pointer, and blocks change sides as it
//! passes them; the whole drag is one undo step.

use eframe::egui::{
    Align2, CursorIcon, FontId, Key, Painter, Pos2, Rect, Response, Sense, Stroke, Ui,
};
use opencalc_core::document::{Region, Section};
use opencalc_core::edit::Edit;

use super::page::{break_strip, break_y};
use super::view::CanvasView;
use super::{CanvasCmd, CanvasUi, Env};
use crate::app::section_break::{blocks, plan_move, Block};

/// The caption under the line: its size, and the room it needs below the line.
pub const CAPTION_SIZE: f32 = 10.0;
const CAPTION_ROOM: f32 = 10.0;
/// How far above the line the pointer still grabs it, and how far below (the caption).
const GRAB_ABOVE: f32 = 5.0;
const GRAB_BELOW: f32 = 15.0;

/// What a marker says.
pub fn caption(s: &Section) -> String {
    if s.name.is_empty() {
        "Section break".to_owned()
    } else {
        format!("Section: {}", s.name)
    }
}

/// Where the line goes in a draft view's break strip: a little above the middle, with
/// the words under it.
pub fn line_y(strip: Rect) -> f32 {
    strip.top() + strip.height() * 0.4
}

/// A break being dragged, as it was when the drag began.
#[derive(Clone, Debug)]
pub struct BreakDrag {
    /// Which break (its place in the worksheet's list).
    pub index: usize,
    /// How far the pointer was below the line when it grabbed it, in document units.
    grab: f32,
    /// The break and the blocks as they were. Each frame plans from these, so a drag can
    /// go back and forth over the same blocks and land exactly where the pointer is.
    section: Section,
    blocks: Vec<Block>,
}

/// Where a marker is on the screen: the area that can be grabbed, and the line in it.
struct Marker {
    rect: Rect,
    line: f32,
}

fn marker(env: &Env, view: &CanvasView, origin: Pos2, s: &Section) -> Marker {
    if env.draft {
        let strip = break_strip(view, &env.page, origin, s.start_page);
        return Marker {
            rect: strip,
            line: line_y(strip),
        };
    }
    let (width, _) = env.page.size();
    let line = view
        .doc_to_screen(Pos2::new(0.0, break_y(&env.page, s)), origin)
        .y;
    let left = view.doc_to_screen(Pos2::ZERO, origin).x;
    let right = view.doc_to_screen(Pos2::new(width, 0.0), origin).x;
    Marker {
        rect: Rect::from_min_max(
            Pos2::new(left, line - GRAB_ABOVE),
            Pos2::new(right, line + GRAB_BELOW),
        ),
        line,
    }
}

/// The colours of whatever the line lies on: the dark desk between the pages in page
/// view is not what it is drawn on any more, so it is the page's paper in both views.
fn colours<'a>(env: &'a Env) -> &'a crate::theme::Theme {
    env.paper
}

/// A blue line across the marker's area, and what the break is called under it.
fn paint_line(painter: &Painter, env: &Env, m: &Marker, s: &Section, selected: bool) {
    let theme = colours(env);
    if selected {
        painter.rect_filled(m.rect, 0.0, theme.selection.gamma_multiply(0.12));
    }
    let width: f32 = if selected { 3.0 } else { 2.0 };
    painter.hline(
        m.rect.x_range(),
        m.line,
        Stroke::new(width, theme.selection),
    );
    if m.rect.bottom() - m.line >= CAPTION_ROOM {
        painter.text(
            Pos2::new(m.rect.left() + 4.0, m.line + 2.0),
            Align2::LEFT_TOP,
            caption(s),
            FontId::proportional(CAPTION_SIZE),
            theme.text,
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
    for (i, s) in list.iter().enumerate() {
        let m = marker(env, view, origin, s);
        if !m.rect.intersects(ui.clip_rect()) {
            continue;
        }
        let r = ui.interact(
            m.rect,
            ui.id().with(("section-marker", i)),
            Sense::click_and_drag(),
        );
        if r.clicked() || r.drag_started() {
            st.section = Some(i);
            st.selection.clear();
            hit = true;
        }
        if r.drag_started() {
            // Measured from where the button went down: egui only starts a drag once the
            // pointer has moved a few pixels, and the line must not lag by that much.
            let pressed = ui
                .input(|i| i.pointer.press_origin())
                .or(r.interact_pointer_pos());
            if let Some(p) = pressed {
                let line = view.screen_to_doc(Pos2::new(0.0, m.line), origin).y;
                st.break_drag = Some(BreakDrag {
                    index: i,
                    grab: view.screen_to_doc(p, origin).y - line,
                    section: s.clone(),
                    blocks: blocks(regions, &st.sizes),
                });
            }
        }
        if r.dragged() {
            drag(&r, scene, st, i, cmds);
        }
        if r.drag_stopped() {
            st.break_drag = None;
            cmds.push(CanvasCmd::Seal);
        }
        if r.hovered() || r.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
        }
        paint_line(ui.painter(), env, &m, s, st.section == Some(i));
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

/// One frame of a drag: put the line where the pointer is, and the blocks where that
/// leaves them.
fn drag(
    r: &Response,
    (env, view, origin): (&Env, &CanvasView, Pos2),
    st: &CanvasUi,
    index: usize,
    cmds: &mut Vec<CanvasCmd>,
) {
    let (Some(d), Some(p)) = (&st.break_drag, r.interact_pointer_pos()) else {
        return;
    };
    if d.index != index {
        return;
    }
    let line = view.screen_to_doc(p, origin).y - d.grab;
    let plan = plan_move(&env.page, &d.blocks, &d.section, line, st.grid.step());
    cmds.push(CanvasCmd::Edit(Edit::SetBreak {
        index,
        at: Some(plan.at),
        moves: plan.moves,
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_is_in_the_upper_middle_of_a_strip_with_room_under_it_for_the_words() {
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

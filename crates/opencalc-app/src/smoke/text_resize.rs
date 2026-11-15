//! A text block's width is its own to change: its two side handles, and the text wraps.

#![cfg(test)]

use eframe::egui::{vec2, Event};
use opencalc_core::document::{Point, RegionId, RegionKind};

use super::{press, release, Harness};
use crate::canvas::resize::{Handle, MIN_TEXT_WIDTH};
use crate::commands::CommandId;

const WORDS: &str = "a long note that will wrap onto several lines once it is narrow enough";

fn text_block(h: &mut Harness) -> RegionId {
    h.app.state.snap = false;
    let id = h.app.state.sheets[0].add(
        RegionKind::Text {
            text: WORDS.to_owned(),
        },
        Point::new(120.0, 700.0),
    );
    h.app.state.sheets[0].canvas.selection = vec![id];
    h.app.state.sheets[0].view.offset.y -= 300.0;
    h.frame();
    h.frame();
    id
}

fn handle_screen(h: &Harness, id: RegionId, handle: Handle) -> eframe::egui::Pos2 {
    let sheet = h.sheet();
    let r = sheet.doc.region(id).unwrap();
    let doc = handle.point(crate::canvas::adapt::rect_of(r, &sheet.canvas.sizes));
    sheet.view.doc_to_screen(doc, h.app.state.viewport.min)
}

fn drag_by(h: &mut Harness, from: eframe::egui::Pos2, by: eframe::egui::Vec2) {
    h.frame_with(vec![Event::PointerMoved(from)]);
    h.frame_with(vec![press(from)]);
    for k in 1..=6 {
        h.frame_with(vec![Event::PointerMoved(from + by * (k as f32 / 6.0))]);
    }
    h.frame_with(vec![release(from + by)]);
    h.frame();
}

fn height(h: &Harness, id: RegionId) -> f32 {
    h.sheet().canvas.sizes[&id].y
}

#[test]
fn the_right_handle_narrows_the_block_and_the_text_wraps_taller() {
    let mut h = Harness::new();
    h.settle();
    let id = text_block(&mut h);
    let before = h.sheet().doc.region(id).unwrap().clone();
    let tall = height(&h, id);
    let zoom = h.sheet().view.zoom;
    let from = handle_screen(&h, id, Handle::E);
    drag_by(&mut h, from, vec2(-120.0 * zoom, 0.0));
    let r = h.sheet().doc.region(id).unwrap();
    assert_eq!(r.pos, before.pos, "the left side stays");
    assert!(
        (r.size.w - (before.size.w - 120.0)).abs() < 2.0,
        "{:?}",
        r.size
    );
    assert!(height(&h, id) > tall, "narrower, so more lines");
    h.command(CommandId::EditUndo);
    assert_eq!(h.sheet().doc.region(id).unwrap().size, before.size);
}

#[test]
fn the_left_handle_moves_the_left_side_and_keeps_the_right() {
    let mut h = Harness::new();
    h.settle();
    let id = text_block(&mut h);
    let before = h.sheet().doc.region(id).unwrap().clone();
    let zoom = h.sheet().view.zoom;
    let from = handle_screen(&h, id, Handle::W);
    drag_by(&mut h, from, vec2(40.0 * zoom, 0.0));
    let r = h.sheet().doc.region(id).unwrap();
    assert!((r.pos.x - (before.pos.x + 40.0)).abs() < 2.0, "{:?}", r.pos);
    assert!(((r.pos.x + r.size.w) - (before.pos.x + before.size.w)).abs() < 2.0);
}

#[test]
fn a_text_block_cannot_be_made_narrower_than_a_few_characters() {
    let mut h = Harness::new();
    h.settle();
    let id = text_block(&mut h);
    let zoom = h.sheet().view.zoom;
    let from = handle_screen(&h, id, Handle::E);
    drag_by(&mut h, from, vec2(-2000.0 * zoom, 0.0));
    let w = h.sheet().doc.region(id).unwrap().size.w;
    assert!((w - MIN_TEXT_WIDTH).abs() < 1.0, "{w}");
}

#[test]
fn a_locked_text_block_cannot_be_resized() {
    let mut h = Harness::new();
    h.settle();
    let id = text_block(&mut h);
    h.app.state.sheets[0].edit(opencalc_core::edit::Edit::SetLocked { id, locked: true });
    h.frame();
    let before = h.sheet().doc.region(id).unwrap().size;
    let zoom = h.sheet().view.zoom;
    let from = handle_screen(&h, id, Handle::E);
    drag_by(&mut h, from, vec2(-100.0 * zoom, 0.0));
    assert_eq!(h.sheet().doc.region(id).unwrap().size, before);
}

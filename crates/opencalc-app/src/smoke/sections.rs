//! Section break markers on the page: the command, the marker and its panel.

#![cfg(test)]

use eframe::egui::{self, Event, Pos2};

use super::{press, release, Harness};
use crate::canvas::page::{page_rect, GAP};
use crate::commands::CommandId;
use crate::panels::properties::{wanted, Kind};

/// The middle of the marker above the page a section starts on, on the screen.
fn marker(h: &Harness, start_page: usize) -> Pos2 {
    let sheet = h.sheet();
    let top = page_rect(&sheet.doc.page(), start_page).min;
    let at = Pos2::new(top.x + 40.0, top.y - GAP / 2.0);
    sheet.view.doc_to_screen(at, h.app.state.viewport.min)
}

#[test]
fn the_command_adds_a_break_selects_it_and_opens_its_settings() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::DocSectionBreak);
    h.frame();
    assert_eq!(h.sheet().doc.sections().len(), 1);
    assert_eq!(
        h.sheet().canvas.section,
        Some(0),
        "still selected after frames"
    );
    assert_eq!(wanted(&h.app.state), Some(Kind::Section));
}

#[test]
fn clicking_the_marker_selects_it_and_blank_page_lets_go() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::DocSectionBreak);
    h.app.state.sheets[0].canvas.section = None;
    h.frame();
    assert_eq!(wanted(&h.app.state), None);
    let at = marker(&h, 1);
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    h.frame();
    assert_eq!(
        h.sheet().canvas.section,
        Some(0),
        "a click on the marker selects it"
    );
    // A click on blank page, away from the marker, lets it go.
    let blank = egui::pos2(
        h.app.state.viewport.center().x + 150.0,
        h.app.state.viewport.min.y + 60.0,
    );
    h.frame_with(vec![Event::PointerMoved(blank)]);
    h.frame_with(vec![press(blank)]);
    h.frame_with(vec![release(blank)]);
    h.frame();
    assert_eq!(h.sheet().canvas.section, None);
}

#[test]
fn dragging_the_marker_moves_the_break_to_another_page_in_one_undo_step() {
    use opencalc_core::document::{Point, RegionKind};
    let mut h = Harness::new();
    h.settle();
    let (_, page_h) = h.sheet().doc.page().size();
    // Content far down, so that pages 1 to 3 all exist.
    h.app.state.sheets[0].add(
        RegionKind::math("a := 1"),
        Point::new(40.0, 2.0 * (page_h + GAP) + 50.0),
    );
    h.settle();
    h.command(CommandId::DocSectionBreak);
    assert_eq!(h.sheet().doc.sections()[0].start_page, 1);
    let from = marker(&h, 1);
    let to = marker(&h, 2);
    h.frame_with(vec![Event::PointerMoved(from)]);
    h.frame_with(vec![press(from)]);
    for step in 1..=10 {
        let at = from + (to - from) * (step as f32 / 10.0);
        h.frame_with(vec![Event::PointerMoved(at)]);
    }
    h.frame_with(vec![release(to)]);
    h.frame();
    assert_eq!(h.sheet().doc.sections()[0].start_page, 2, "moved to page 3");
    assert_eq!(h.sheet().canvas.section, Some(0));
    h.command(CommandId::EditUndo);
    assert_eq!(
        h.sheet().doc.sections()[0].start_page,
        1,
        "the whole drag is one step"
    );
}

#[test]
fn delete_removes_the_selected_break() {
    use eframe::egui::{Key, Modifiers};
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::DocSectionBreak);
    h.key(Key::Delete, Modifiers::NONE);
    h.frame();
    assert!(h.sheet().doc.sections().is_empty());
    assert_eq!(h.sheet().canvas.section, None);
}

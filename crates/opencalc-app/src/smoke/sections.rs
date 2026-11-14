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

#[test]
fn a_click_between_two_blocks_then_a_break_splits_the_page_there() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = false;
    // The first two blocks of the sample, top to bottom.
    let mut regions: Vec<_> = h
        .sheet()
        .doc
        .regions()
        .iter()
        .map(|r| (r.id, r.pos.y))
        .collect();
    regions.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (above, below) = (regions[1], regions[2]);
    // Click on blank page, to the left of everything, halfway between them.
    let doc_y = (above.1 + below.1) / 2.0;
    let at = h
        .sheet()
        .view
        .doc_to_screen(Pos2::new(20.0, doc_y), h.app.state.viewport.min);
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    h.frame();
    h.command(CommandId::DocSectionBreak);
    let top_of_page_two = page_rect(&h.sheet().doc.page(), 1).min.y;
    let y_of = |h: &Harness, id| h.sheet().doc.region(id).unwrap().pos.y;
    assert_eq!(
        y_of(&h, above.0),
        above.1,
        "the block above the click stays"
    );
    assert!(
        y_of(&h, below.0) > top_of_page_two,
        "the block below it is on page two: {} against {top_of_page_two}",
        y_of(&h, below.0)
    );
    // Every block that was lower down went with it.
    for (id, y) in &regions {
        assert_eq!(
            y_of(&h, *id) > top_of_page_two,
            *y >= doc_y,
            "{id:?} at {y}"
        );
    }
}

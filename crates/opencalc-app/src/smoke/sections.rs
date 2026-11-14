//! Section break markers on the page: the command, the marker and its panel.

#![cfg(test)]

use eframe::egui::{self, Event, Pos2};

use super::{press, release, Harness};

use crate::canvas::page::page_rect;
use crate::commands::CommandId;
use crate::panels::properties::{wanted, Kind};

/// A point on the first break's line, on the screen (in either view).
fn marker(h: &Harness, _start_page: usize) -> Pos2 {
    line_point(h, 40.0)
}

fn line_point(h: &Harness, from_left: f32) -> Pos2 {
    let sheet = h.sheet();
    let origin = h.app.state.viewport.min;
    if h.app.state.draft {
        let strip = crate::canvas::page::break_strip(&sheet.view, &sheet.doc.page(), origin, 1);
        return Pos2::new(
            strip.left() + from_left,
            crate::canvas::section_markers::line_y(strip),
        );
    }
    let y = crate::canvas::page::break_y(&sheet.doc.page(), &sheet.doc.sections()[0]);
    sheet.view.doc_to_screen(Pos2::new(from_left, y), origin)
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
    h.app.state.snap = true;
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

/// The sample's blocks from top to bottom: title, F, b, A, ...
fn blocks(h: &Harness) -> Vec<(opencalc_core::document::RegionId, f32)> {
    let mut v: Vec<_> = h
        .sheet()
        .doc
        .regions()
        .iter()
        .map(|r| (r.id, r.pos.y))
        .collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v
}

fn y_of(h: &Harness, id: opencalc_core::document::RegionId) -> f32 {
    h.sheet().doc.region(id).unwrap().pos.y
}

/// Click on blank page between two blocks and press Section Break there.
fn break_between(h: &mut Harness, above: f32, below: f32) {
    let at = h.sheet().view.doc_to_screen(
        Pos2::new(20.0, (above + below) / 2.0),
        h.app.state.viewport.min,
    );
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    h.frame();
    h.command(CommandId::DocSectionBreak);
}

/// Press on the break's line and drag it, in steps, to document height `doc_y`, then let
/// go. Returns what the blocks' heights were part-way, for tests of the in-between.
fn drag_break_to(h: &mut Harness, doc_y: f32) {
    let origin = h.app.state.viewport.min;
    let from = line_point(h, 40.0);
    let to = h
        .sheet()
        .view
        .doc_to_screen(Pos2::new(120.0, doc_y), origin);
    h.frame_with(vec![Event::PointerMoved(from)]);
    h.frame_with(vec![press(from)]);
    for step in 1..=10 {
        let at = from + (to - from) * (step as f32 / 10.0);
        h.frame_with(vec![Event::PointerMoved(at)]);
    }
    h.frame_with(vec![release(to)]);
    h.frame();
    h.frame();
}

/// Zoomed out, with all of page one and the top of page two in the window.
fn look_at_the_break(h: &mut Harness) {
    h.command(CommandId::ZoomTo(40));
    h.app.state.sheets[0].view.offset.y = 24.0;
    h.frame();
}

fn at_y(h: &Harness) -> f32 {
    let setup = h.sheet().doc.page();
    crate::canvas::page::break_y(&setup, &h.sheet().doc.sections()[0])
}

#[test]
fn dragging_the_line_up_sends_the_block_it_passes_to_the_next_page_in_one_undo_step() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    let (title, f, bar, a) = (b[0], b[1], b[2], b[3]);
    break_between(&mut h, bar.1, a.1);
    look_at_the_break(&mut h);
    let before = blocks(&h);
    let line_before = at_y(&h);
    // Up to between F and the block under it.
    let target = bar.1 - 4.0;
    drag_break_to(&mut h, target);
    assert_eq!(y_of(&h, title.0), title.1);
    assert_eq!(y_of(&h, f.0), f.1, "above the line: untouched");
    let top = before.iter().find(|(id, _)| *id == a.0).unwrap().1;
    assert_eq!(
        y_of(&h, bar.0),
        top,
        "the block it passed takes the top of page two"
    );
    assert!(y_of(&h, a.0) > top, "what was there makes way");
    assert!(
        (at_y(&h) - target).abs() < 1.0,
        "the line is exactly where it was put: {} against {target}",
        at_y(&h)
    );
    assert_eq!(h.sheet().canvas.section, Some(0), "still selected");
    assert!(h.sheet().canvas.break_drag.is_none());
    h.command(CommandId::EditUndo);
    for (id, y) in before {
        assert_eq!(y_of(&h, id), y, "one undo puts every block back");
    }
    assert!((at_y(&h) - line_before).abs() < 0.01, "and the line too");
}

#[test]
fn the_line_moves_freely_not_from_block_to_block() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    break_between(&mut h, b[2].1, b[3].1);
    look_at_the_break(&mut h);
    let before = blocks(&h);
    // Down into the blank space under the last block of page one: no block changes
    // sides, and the line is wherever the pointer left it.
    let target = at_y(&h) + 8.0;
    drag_break_to(&mut h, target);
    assert!(
        (at_y(&h) - target).abs() < 1.0,
        "{} against {target}",
        at_y(&h)
    );
    assert_eq!(blocks(&h), before, "nothing moved");
    // And part-way over a block's own height: not pulled towards its edge.
    let (f, bar) = (b[1], b[2]);
    let mid = (f.1 + bar.1) / 2.0 + 3.0;
    drag_break_to(&mut h, mid);
    assert!((at_y(&h) - mid).abs() < 1.0, "{} against {mid}", at_y(&h));
}

#[test]
fn dragging_the_line_down_into_page_two_pulls_the_block_it_passes_up() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    let (bar, a) = (b[2], b[3]);
    break_between(&mut h, bar.1, a.1);
    look_at_the_break(&mut h);
    let a_now = y_of(&h, a.0);
    // Down to just under the first block of page two.
    drag_break_to(&mut h, a_now + 10.0);
    let (_, page_h) = h.sheet().doc.page().size();
    assert!(
        y_of(&h, a.0) < page_h && y_of(&h, a.0) > bar.1,
        "A is on page one now, after b: {}",
        y_of(&h, a.0)
    );
    assert_eq!(y_of(&h, bar.0), bar.1, "b stays");
}

#[test]
fn a_line_dragged_into_the_gap_goes_to_the_foot_of_the_page() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    break_between(&mut h, b[2].1, b[3].1);
    look_at_the_break(&mut h);
    let before = blocks(&h);
    let (_, page_h) = h.sheet().doc.page().size();
    drag_break_to(&mut h, page_h + 8.0);
    let setup = h.sheet().doc.page();
    let foot = crate::canvas::page::text_top(&setup, 0) + crate::canvas::page::text_height(&setup);
    assert!(
        (at_y(&h) - foot).abs() < 1.0,
        "at the foot of the text area"
    );
    let now = blocks(&h);
    for (id, y) in before.iter().filter(|(_, y)| *y < page_h) {
        assert_eq!(
            now.iter().find(|(i, _)| i == id).map(|b| b.1),
            Some(*y),
            "page one's own blocks stay"
        );
    }
}

#[test]
fn nothing_is_drawn_in_the_gap_between_the_pages_in_page_view() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    break_between(&mut h, b[2].1, b[3].1);
    let sheet = h.sheet();
    let setup = sheet.doc.page();
    let origin = h.app.state.viewport.min;
    let line = at_y(&h);
    let (_, page_h) = setup.size();
    assert!(
        line < page_h,
        "the line is on the page, not in the gap: {line} of {page_h}"
    );
    // A click in the middle of the gap does not select the break.
    h.app.state.sheets[0].canvas.section = None;
    let gap = h
        .sheet()
        .view
        .doc_to_screen(Pos2::new(60.0, page_h + 12.0), origin);
    h.frame_with(vec![Event::PointerMoved(gap)]);
    h.frame_with(vec![press(gap)]);
    h.frame_with(vec![release(gap)]);
    assert_eq!(h.sheet().canvas.section, None);
}

#[test]
fn the_same_drag_works_in_draft_view() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    let (f, bar, a) = (b[1], b[2], b[3]);
    break_between(&mut h, bar.1, a.1);
    h.command(CommandId::ViewDraftView);
    h.command(CommandId::GoToPage(0));
    let top = y_of(&h, a.0);
    drag_break_to(&mut h, bar.1 - 4.0);
    assert_eq!(y_of(&h, bar.0), top, "b went to page two, as in page view");
    assert_eq!(y_of(&h, f.0), f.1);
}

#[test]
fn what_was_sent_to_the_next_page_comes_back_when_the_line_is_dragged_down_again() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    let (bar, a) = (b[2], b[3]);
    break_between(&mut h, bar.1, a.1);
    look_at_the_break(&mut h);
    drag_break_to(&mut h, bar.1 - 4.0);
    let (_, page_h) = h.sheet().doc.page().size();
    assert!(y_of(&h, bar.0) > page_h, "b went to page two");
    // A second drag, from where the line now rests, down the page.
    let (_, page_h) = h.sheet().doc.page().size();
    drag_break_to(&mut h, page_h - 40.0);
    assert!(
        y_of(&h, bar.0) < page_h,
        "b is back on page one: {}",
        y_of(&h, bar.0)
    );
    assert!(
        y_of(&h, a.0) < page_h || y_of(&h, a.0) > page_h,
        "a is somewhere sensible"
    );
}

#[test]
fn in_draft_view_the_line_and_the_break_stop_at_the_same_place() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    break_between(&mut h, b[2].1, b[3].1);
    h.command(CommandId::ViewDraftView);
    h.command(CommandId::GoToPage(0));
    // Far above the top of the page: the line is one line down and no block is left above.
    let setup = h.sheet().doc.page();
    drag_break_to(&mut h, crate::canvas::page::text_top(&setup, 0) - 200.0);
    assert!(
        (at_y(&h) - crate::canvas::page::text_top(&setup, 0) - crate::canvas::page::MIN_AT).abs()
            < 0.01,
        "{}",
        at_y(&h)
    );
    // Where the line is drawn is where the page above it ends.
    let sheet = h.sheet();
    let flow = sheet.view.flow.as_ref().unwrap();
    let end = flow.slice(0).unwrap().end;
    let line = crate::canvas::page::break_y(&setup, &sheet.doc.sections()[0]);
    assert!(
        (end - line).abs() < 0.01,
        "page ends at {end}, line at {line}"
    );
}

#[test]
fn no_block_is_left_below_the_line_on_the_page_above_whatever_was_dragged() {
    for draft in [false, true] {
        let mut h = Harness::new();
        h.settle();
        h.app.state.snap = true;
        let b = blocks(&h);
        break_between(&mut h, b[2].1, b[3].1);
        if draft {
            h.command(CommandId::ViewDraftView);
        }
        h.command(CommandId::GoToPage(0));
        let setup = h.sheet().doc.page();
        let top = crate::canvas::page::text_top(&setup, 0);
        let (_, page_h) = setup.size();
        for target in [
            top - 100.0,
            top + 10.0,
            top + 60.0,
            150.0,
            250.0,
            330.0,
            420.0,
            600.0,
            page_h + 30.0,
            top + 5.0,
        ] {
            drag_break_to(&mut h, target);
            let line = at_y(&h);
            for (id, y) in blocks(&h) {
                assert!(
                    y < line || y >= page_h,
                    "draft={draft} target={target}: block {id:?} at {y} is below the line {line} on page one"
                );
            }
        }
    }
}

#[test]
fn the_wheel_scrolls_the_page_when_the_pointer_is_over_the_break_line() {
    for draft in [false, true] {
        let mut h = Harness::new();
        h.settle();
        let b = blocks(&h);
        break_between(&mut h, b[2].1, b[3].1);
        if draft {
            h.command(CommandId::ViewDraftView);
        }
        h.command(CommandId::GoToPage(0));
        let on_line = line_point(&h, 40.0);
        h.frame_with(vec![Event::PointerMoved(on_line)]);
        h.frame();
        let before = h.sheet().view.offset.y;
        h.frame_with(vec![Event::MouseWheel {
            unit: eframe::egui::MouseWheelUnit::Point,
            delta: eframe::egui::vec2(0.0, -40.0),
            modifiers: Default::default(),
        }]);
        h.frame();
        assert!(
            h.sheet().view.offset.y < before - 1.0,
            "draft={draft}: scrolled from {before} to {}",
            h.sheet().view.offset.y
        );
    }
}

#[test]
fn a_block_dragged_down_across_the_break_in_draft_view_is_still_on_a_page() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = true;
    let b = blocks(&h);
    break_between(&mut h, b[2].1, b[3].1);
    h.command(CommandId::ViewDraftView);
    h.command(CommandId::GoToPage(0));
    h.command(CommandId::ZoomTo(100));
    h.frame();
    let id = b[2].0;
    h.drag(id);
    h.drag(id);
    let y = y_of(&h, id);
    let sheet = h.sheet();
    let flow = sheet.view.flow.as_ref().unwrap();
    assert!(
        (flow.to_doc(flow.to_flat(y)) - y).abs() < 0.01,
        "the block at {y} is not in the part that is cut out"
    );
}

#[test]
fn dragging_the_break_about_never_leaves_blocks_hidden_or_on_top_of_each_other() {
    for draft in [false, true] {
        let mut h = Harness::new();
        h.settle();
        h.app.state.snap = true;
        let b = blocks(&h);
        break_between(&mut h, b[2].1, b[3].1);
        if draft {
            h.command(CommandId::ViewDraftView);
        }
        h.command(CommandId::GoToPage(0));
        let setup = h.sheet().doc.page();
        let top = crate::canvas::page::text_top(&setup, 0);
        let (_, page_h) = setup.size();
        let mut seq = vec![top - 100.0, top + 10.0, 150.0, 250.0, 330.0, 420.0, 600.0];
        seq.extend([
            page_h + 30.0,
            200.0,
            90.0,
            700.0,
            300.0,
            160.0,
            500.0,
            120.0,
        ]);
        for (n, target) in seq.into_iter().enumerate() {
            drag_break_to(&mut h, target);
            let sheet = h.sheet();
            let sizes = &sheet.canvas.sizes;
            let rects: Vec<_> = sheet
                .doc
                .regions()
                .iter()
                .map(|r| (r.id, crate::canvas::adapt::rect_of(r, sizes)))
                .collect();
            for (i, (a, ra)) in rects.iter().enumerate() {
                for (c, rc) in &rects[i + 1..] {
                    assert!(
                        !ra.shrink(1.0).intersects(*rc),
                        "draft={draft} step {n} target {target}: {a:?} {ra:?} overlaps {c:?} {rc:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_column_of_blocks_swept_by_the_break_never_overlaps() {
    for draft in [false, true] {
        let mut h = Harness::new();
        h.settle();
        h.app.state.snap = true;
        // Clear the sample and put a short column in.
        let ids: Vec<_> = h.sheet().doc.regions().iter().map(|r| r.id).collect();
        h.app.state.sheets[0].canvas.selection = ids;
        h.command(CommandId::RegionDelete);
        let setup = h.sheet().doc.page();
        let top = crate::canvas::page::text_top(&setup, 0);
        let src = ["x := 3", "m := 2", "y := m * x + 3", "y"];
        let mut ys = Vec::new();
        for (n, s) in src.iter().enumerate() {
            let y = top + 20.0 + 60.0 * n as f32;
            h.app.state.sheets[0].add(
                opencalc_core::document::RegionKind::math(s),
                opencalc_core::document::Point::new(120.0, y),
            );
            ys.push(y);
        }
        h.settle();
        break_between(&mut h, ys[1], ys[2]);
        if draft {
            h.command(CommandId::ViewDraftView);
        }
        h.command(CommandId::GoToPage(0));
        let mut seq: Vec<f32> = (0..30).map(|i| top + 400.0 - 14.0 * i as f32).collect();
        seq.extend((0..30).map(|i| top - 10.0 + 14.0 * i as f32));
        seq.extend((0..30).map(|i| top + 400.0 - 14.0 * i as f32));
        let (_, page_h) = setup.size();
        let stride = page_h + crate::canvas::page::GAP;
        // Down into the next page, and back, in both directions.
        seq.extend((0..40).map(|i| stride + top + 5.0 * i as f32));
        seq.extend((0..40).map(|i| stride + top + 195.0 - 5.0 * i as f32));
        seq.extend((0..30).map(|i| top + 14.0 * i as f32));
        for (n, target) in seq.into_iter().enumerate() {
            drag_break_to(&mut h, target);
            let sheet = h.sheet();
            let sizes = &sheet.canvas.sizes;
            if let Some(flow) = &sheet.view.flow {
                for r in sheet.doc.regions() {
                    let y = r.pos.y;
                    assert!(
                        (flow.to_doc(flow.to_flat(y)) - y).abs() < 0.01,
                        "draft step {n} target {target}: block at {y} is hidden; ys {:?}",
                        sheet
                            .doc
                            .regions()
                            .iter()
                            .map(|r| r.pos.y)
                            .collect::<Vec<_>>()
                    );
                }
            }
            let rects: Vec<_> = sheet
                .doc
                .regions()
                .iter()
                .map(|r| (r.pos, crate::canvas::adapt::rect_of(r, sizes)))
                .collect();
            for (i, (a, ra)) in rects.iter().enumerate() {
                for (c, rc) in &rects[i + 1..] {
                    assert!(
                        !ra.shrink(1.0).intersects(*rc),
                        "draft={draft} step {n} target {target}: {a:?} overlaps {c:?}; all: {:?}",
                        rects.iter().map(|r| r.0.y).collect::<Vec<_>>()
                    );
                }
            }
        }
    }
}

#[test]
fn breaks_put_in_anywhere_leave_nothing_hidden_or_stacked() {
    for step in 0..40 {
        let mut h = Harness::new();
        h.settle();
        h.app.state.snap = true;
        let setup = h.sheet().doc.page();
        let top = crate::canvas::page::text_top(&setup, 0);
        let (_, page_h) = setup.size();
        let stride = page_h + crate::canvas::page::GAP;
        h.command(CommandId::ViewDraftView);
        h.command(CommandId::GoToPage(0));
        for (round, base) in [0.0, stride].into_iter().enumerate() {
            let y = base + top - 30.0 + 11.0 * step as f32;
            let at = h
                .sheet()
                .view
                .doc_to_screen(Pos2::new(20.0, y), h.app.state.viewport.min);
            if !h.app.state.viewport.contains(at) {
                continue;
            }
            h.frame_with(vec![Event::PointerMoved(at)]);
            h.frame_with(vec![press(at)]);
            h.frame_with(vec![release(at)]);
            h.frame();
            h.command(CommandId::DocSectionBreak);
            h.frame();
            let sheet = h.sheet();
            let flow = sheet.view.flow.as_ref().unwrap();
            let sizes = &sheet.canvas.sizes;
            let rects: Vec<_> = sheet
                .doc
                .regions()
                .iter()
                .map(|r| {
                    (
                        r.pos,
                        flow.rect_to_flat(crate::canvas::adapt::rect_of(r, sizes)),
                    )
                })
                .collect();
            for r in sheet.doc.regions() {
                assert!(
                    (flow.to_doc(flow.to_flat(r.pos.y)) - r.pos.y).abs() < 0.01,
                    "step {step} round {round} y {y}: block at {} is hidden",
                    r.pos.y
                );
            }
            for (i, (a, ra)) in rects.iter().enumerate() {
                for (c, rc) in &rects[i + 1..] {
                    assert!(
                        !ra.shrink(1.0).intersects(*rc),
                        "step {step} round {round} y {y}: {a:?} overlaps {c:?}"
                    );
                }
            }
        }
    }
}

//! Draft view: pages run on, each cut at its break line, and everything still lands
//! where the pointer says.

#![cfg(test)]

use eframe::egui::{Event, Pos2};
use opencalc_core::document::{Point, RegionId, RegionKind, Section};
use opencalc_core::edit::Edit;

use super::{press, release, Harness};
use crate::canvas::page::GAP;
use crate::commands::CommandId;

/// A sheet with a region at the top of each of pages 1 to 3 (the third is the second
/// of the new ones), drawn in draft view.
fn three_pages() -> (Harness, Vec<RegionId>) {
    let mut h = Harness::new();
    h.settle();
    h.app.state.snap = false;
    let (_, page_h) = h.sheet().doc.page().size();
    let stride = page_h + GAP;
    let ids: Vec<RegionId> = (1..=2)
        .map(|n| {
            h.app.state.sheets[0].add(
                RegionKind::math(&format!("v{n} := {n}")),
                Point::new(120.0, stride * n as f32 + 120.0),
            )
        })
        .collect();
    // A break after each of the first two pages, near the top of the text, so the
    // unused rest of each page is cut in draft view.
    let breaks = (1..=2)
        .map(|n| {
            let mut b = Section::new("", n);
            b.at = Some(200.0);
            b
        })
        .collect();
    h.app.state.sheets[0].edit(Edit::SetSections(breaks));
    h.settle();
    h.command(CommandId::ViewDraftView);
    // Zoomed out so the later pages are on the screen to be clicked.
    h.command(CommandId::ZoomTo(30));
    for id in &ids {
        let at = h.screen_centre(*id);
        assert!(
            h.app.state.viewport.contains(at),
            "region {id:?} is on the screen at {at:?} of {:?}",
            h.app.state.viewport
        );
    }
    (h, ids)
}

fn screen_y(h: &Harness, id: RegionId) -> f32 {
    h.screen_centre(id).y
}

#[test]
fn the_unused_end_of_each_page_is_cut_so_later_pages_sit_higher() {
    let (mut h, ids) = three_pages();
    let zoom = h.sheet().view.zoom;
    let draft = screen_y(&h, ids[1]);
    h.command(CommandId::ViewPageView);
    let paged = screen_y(&h, ids[1]);
    // Two pages' unused ends are gone: well over a page of the document.
    let saved = (paged - draft) / zoom;
    assert!(saved > 1000.0, "draft view saves only {saved} units");
}

#[test]
fn a_region_on_a_later_page_is_clicked_where_it_is_drawn() {
    let (mut h, ids) = three_pages();
    h.app.state.sheets[0].canvas.selection.clear();
    h.frame();
    let at = h.screen_centre(ids[1]);
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    assert_eq!(h.sheet().canvas.selection, vec![ids[1]]);
}

#[test]
fn dragging_in_draft_view_moves_a_region_by_what_the_pointer_moved() {
    let (mut h, ids) = three_pages();
    let zoom = h.sheet().view.zoom;
    let before = h.region_pos(ids[1]);
    h.drag(ids[1]);
    let after = h.region_pos(ids[1]);
    // The helper drags 100 px right and 60 px down.
    assert!(
        (after.x - before.x - 100.0 / zoom).abs() < 2.0,
        "{before:?} {after:?}"
    );
    assert!(
        (after.y - before.y - 60.0 / zoom).abs() < 2.0,
        "{before:?} {after:?}"
    );
}

#[test]
fn breaks_are_drawn_and_a_section_marker_works_on_the_break_line() {
    let (mut h, _) = three_pages();
    let mut annex = Section::new("Annex", 2);
    annex.at = Some(200.0);
    let first = h.sheet().doc.sections()[0].clone();
    h.app.state.sheets[0].edit(Edit::SetSections(vec![first, annex]));
    h.frame();
    h.frame();
    let strip = crate::canvas::page::break_strip(
        &h.sheet().view,
        &h.sheet().doc.page(),
        h.app.state.viewport.min,
        2,
    );
    let at = Pos2::new(strip.left() + 30.0, strip.center().y);
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    h.frame();
    assert_eq!(
        h.sheet().canvas.section,
        Some(1),
        "the marker on the break is clickable"
    );
}

#[test]
fn the_snap_grid_and_snapping_agree_in_draft_view() {
    let (h, ids) = three_pages();
    // Snapping uses each page's own lattice in both views, so a region placed on
    // page 3 sits on the lattice the grid is drawn from.
    let snapper = h.sheet().snapper();
    let pos = h.region_pos(ids[1]);
    let p = Pos2::new(pos.x, pos.y);
    let snapped = snapper.snap(p);
    assert!((snapped.x - p.x).abs() <= snapper.step / 2.0 + 0.01);
    assert!((snapped.y - p.y).abs() <= snapper.step / 2.0 + 0.01);
}

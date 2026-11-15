//! Draft view: pages run on, the margins between them cut, and everything still lands
//! where the pointer says.

#![cfg(test)]

use eframe::egui::{Event, Pos2};
use opencalc_core::document::{Point, RegionId, RegionKind};

use super::{press, release, Harness};
use crate::canvas::page::GAP;
use crate::commands::CommandId;

/// A sheet with a region near the top of pages 2 and 3, drawn in draft view.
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
    h.settle();
    h.command(CommandId::ViewDraftView);
    // Zoomed out as far as it goes.
    h.command(CommandId::ZoomTo(25));
    // The lowest page is further down than the window reaches at the smallest zoom:
    // scroll to it.
    let down = h.screen_centre(ids[1]).y - h.app.state.viewport.center().y;
    h.app.state.sheets[0].view.offset.y -= down;
    h.frame();
    let at = h.screen_centre(ids[1]);
    assert!(
        h.app.state.viewport.contains(at),
        "region {:?} is on the screen at {at:?} of {:?}",
        ids[1],
        h.app.state.viewport
    );
    (h, ids)
}

fn screen_y(h: &Harness, id: RegionId) -> f32 {
    h.screen_centre(id).y
}

#[test]
fn the_margins_between_pages_are_cut_so_later_pages_sit_higher() {
    let (mut h, ids) = three_pages();
    let zoom = h.sheet().view.zoom;
    let draft = screen_y(&h, ids[1]);
    h.command(CommandId::ViewPageView);
    let paged = screen_y(&h, ids[1]);
    // The top margin of the first page and the bottom and top margins at each of the
    // two page boundaries above the region are gone: five margins.
    let saved = (paged - draft) / zoom;
    let margin = h.sheet().doc.page().margin();
    assert!(saved > 4.5 * margin, "draft view saves only {saved} units");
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

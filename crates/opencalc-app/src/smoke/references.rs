//! Reference marks in Draft view: a chip for a related block that is off the screen, and
//! nothing at all in Render view.

#![cfg(test)]

use eframe::egui::{Event, Pos2};
use opencalc_core::document::{Point, RegionId, RegionKind};

use super::{press, release, Harness};
use crate::canvas::page::GAP;
use crate::commands::CommandId;

/// `F` near the top of page 1 and `s := F * 2` on page 3, with `F` selected.
fn two_ends() -> (Harness, RegionId, RegionId) {
    let mut h = Harness::new();
    h.settle();
    let (_, page_h) = h.sheet().doc.page().size();
    let stride = page_h + GAP;
    let f = h.app.state.sheets[0].add(RegionKind::math("Fq := 10 kN"), Point::new(120.0, 120.0));
    let s = h.app.state.sheets[0].add(
        RegionKind::math("sq := Fq * 2"),
        Point::new(120.0, 2.0 * stride + 120.0),
    );
    h.app.recalculate();
    h.settle();
    h.app.state.sheets[0].view.offset.y = 24.0;
    h.app.state.sheets[0].canvas.selection = vec![f];
    h.frame();
    (h, f, s)
}

/// Where the first chip at the bottom edge is on the screen.
fn bottom_chip(h: &Harness) -> Pos2 {
    let vp = h.app.state.viewport;
    Pos2::new(vp.right() - 60.0, vp.bottom() - 19.0)
}

#[test]
fn a_chip_for_an_off_screen_user_scrolls_to_it_and_keeps_the_selection() {
    let (mut h, f, s) = two_ends();
    let vp = h.app.state.viewport;
    assert!(
        !vp.contains(h.screen_centre(s)),
        "the user starts off the screen"
    );
    let at = bottom_chip(&h);
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    h.frame();
    assert!(vp.contains(h.screen_centre(s)), "scrolled to it");
    assert_eq!(
        h.sheet().canvas.selection,
        vec![f],
        "the click was on the chip, not the page"
    );
}

#[test]
fn render_view_shows_no_chips() {
    let (mut h, _, s) = two_ends();
    h.command(CommandId::ViewRender);
    h.app.state.sheets[0].view.offset.y = 24.0;
    h.frame();
    let at = bottom_chip(&h);
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    assert!(
        !h.app.state.viewport.contains(h.screen_centre(s)),
        "nothing scrolled"
    );
}

#[test]
fn switching_references_off_removes_the_chips() {
    let (mut h, _, s) = two_ends();
    h.command(CommandId::ViewReferences);
    h.app.state.sheets[0].view.offset.y = 24.0;
    h.frame();
    let at = bottom_chip(&h);
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    assert!(
        !h.app.state.viewport.contains(h.screen_centre(s)),
        "no chip, so no scroll"
    );
}

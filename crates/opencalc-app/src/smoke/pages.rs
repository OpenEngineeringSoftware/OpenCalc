//! Adding, moving and removing pages in the running app: the page count shown, where the
//! view goes, and what the blocks do.

#![cfg(test)]

use opencalc_core::document::{Point, RegionKind};

use super::Harness;
use crate::canvas::page::GAP;
use crate::commands::CommandId;

#[test]
fn an_added_page_is_shown_and_the_view_goes_to_it() {
    let mut h = Harness::new();
    h.settle();
    assert_eq!(h.app.state.page, (1, 1));
    h.command(CommandId::DocPageAdd);
    h.settle();
    assert_eq!(h.sheet().doc.pages(), 2);
    assert_eq!(h.app.state.page, (2, 2), "two pages, the new one in view");
    h.command(CommandId::DocPageAdd);
    h.settle();
    assert_eq!(h.app.state.page, (3, 3), "added after the one in view");
}

#[test]
fn moving_a_page_takes_its_blocks_and_keeps_it_in_view() {
    let mut h = Harness::new();
    h.settle();
    let (_, page_h) = h.sheet().doc.page().size();
    let stride = page_h + GAP;
    let id = h.app.state.sheets[0].add(RegionKind::math("a := 1"), Point::new(120.0, 120.0));
    h.command(CommandId::DocPageAdd);
    h.settle();
    h.command(CommandId::GoToPage(0));
    h.settle();
    assert_eq!(h.app.state.page, (1, 2));
    h.command(CommandId::DocPageDown);
    h.settle();
    assert!((h.region_pos(id).y - (stride + 120.0)).abs() < 0.5);
    assert_eq!(h.app.state.page, (2, 2), "the page stays in view");
    h.command(CommandId::DocPageUp);
    h.settle();
    assert!((h.region_pos(id).y - 120.0).abs() < 0.5);
}

#[test]
fn removing_a_page_takes_its_blocks_and_undo_brings_them_back() {
    let mut h = Harness::new();
    h.settle();
    let (_, page_h) = h.sheet().doc.page().size();
    let stride = page_h + GAP;
    let id = h.app.state.sheets[0].add(
        RegionKind::math("a := 1"),
        Point::new(120.0, stride + 120.0),
    );
    h.settle();
    assert_eq!(h.app.state.page.1, 2);
    h.command(CommandId::GoToPage(1));
    h.settle();
    h.command(CommandId::DocPageRemove);
    h.settle();
    assert!(h.sheet().doc.region(id).is_none());
    assert_eq!(h.app.state.page.1, 1);
    h.command(CommandId::EditUndo);
    h.settle();
    assert!(h.sheet().doc.region(id).is_some());
    assert_eq!(h.app.state.page.1, 2);
}

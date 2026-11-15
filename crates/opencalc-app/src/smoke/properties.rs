//! The Properties side panel: tabs for the selected block, the worksheet and its problems,
//! beside the page, not over it. A person chooses the tab and whether it is open;
//! selecting something changes neither.

#![cfg(test)]

use opencalc_core::document::{Point, RegionId, RegionKind};

use super::{Harness, F};
use crate::commands::{CommandId, PropertiesTab};
use crate::panels::properties::{shown_tab, visible, wanted, Kind};

fn add(h: &mut Harness, kind: RegionKind) -> RegionId {
    h.app.state.sheets[0].add(kind, Point::new(40.0, 700.0))
}

fn select(h: &mut Harness, ids: &[RegionId]) {
    h.app.state.sheets[0].canvas.selection = ids.to_vec();
    h.frame();
    h.frame();
}

#[test]
fn each_selection_gets_its_own_block_tab() {
    let mut h = Harness::new();
    h.settle();
    assert_eq!(wanted(&h.app.state), None);
    select(&mut h, &[F]);
    assert_eq!(wanted(&h.app.state), Some(Kind::Math));
    for (kind, expect) in [
        (RegionKind::plot(), Kind::Plot),
        (RegionKind::table(), Kind::Table),
        (RegionKind::picture(), Kind::Picture),
        (
            RegionKind::Text {
                text: "note".into(),
            },
            Kind::Text,
        ),
    ] {
        let id = add(&mut h, kind);
        select(&mut h, &[id]);
        assert_eq!(wanted(&h.app.state), Some(expect));
    }
}

#[test]
fn the_panel_takes_room_from_the_page_instead_of_covering_it() {
    let mut h = Harness::new();
    h.settle();
    h.frame();
    let wide = h.app.state.viewport.width();
    h.command(CommandId::ViewProperties);
    h.frame();
    let narrow = h.app.state.viewport.width();
    assert!(
        narrow < wide - 200.0,
        "the page is narrower beside the panel: {narrow} against {wide}"
    );
    // Closing the panel gives the room back.
    h.command(CommandId::ViewProperties);
    assert!((h.app.state.viewport.width() - wide).abs() < 1.0);
}

#[test]
fn selecting_never_opens_the_panel_or_switches_its_tab() {
    let mut h = Harness::new();
    h.settle();
    let plot = add(&mut h, RegionKind::plot());
    select(&mut h, &[plot]);
    assert!(!h.app.state.properties_open, "a closed panel stays closed");
    select(&mut h, &[F]);
    assert!(!h.app.state.properties_open);
    // Open on the worksheet tab: selecting a plot leaves it there.
    h.command(CommandId::DocPageSetup);
    assert_eq!(visible(&h.app.state), Some(Kind::Worksheet));
    select(&mut h, &[plot]);
    assert_eq!(visible(&h.app.state), Some(Kind::Worksheet));
    let table = add(&mut h, RegionKind::table());
    select(&mut h, &[table]);
    assert_eq!(visible(&h.app.state), Some(Kind::Worksheet));
    // Only a click on the block tab shows the block settings.
    h.command(CommandId::PropertiesShow(PropertiesTab::Block));
    assert_eq!(visible(&h.app.state), Some(Kind::Table));
}

#[test]
fn the_block_tab_is_always_first_and_says_so_when_nothing_is_selected() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::ViewProperties);
    assert_eq!(
        h.app.state.properties_tab,
        PropertiesTab::Block,
        "the first tab to start with"
    );
    assert_eq!(visible(&h.app.state), Some(Kind::Nothing));
    let plot = add(&mut h, RegionKind::plot());
    select(&mut h, &[plot]);
    assert_eq!(
        visible(&h.app.state),
        Some(Kind::Plot),
        "the same tab, now with something"
    );
    select(&mut h, &[]);
    assert_eq!(visible(&h.app.state), Some(Kind::Nothing));
    // Mixed kinds have nothing in common to show, and the tab says that, not "Worksheet".
    let text = add(&mut h, RegionKind::Text { text: "n".into() });
    select(&mut h, &[plot, text]);
    assert_eq!(visible(&h.app.state), Some(Kind::Nothing));
    // Choosing the worksheet tab keeps it, whatever is selected after.
    h.command(CommandId::PropertiesShow(PropertiesTab::Worksheet));
    select(&mut h, &[plot]);
    assert_eq!(shown_tab(&h.app.state), PropertiesTab::Worksheet);
    assert_eq!(visible(&h.app.state), Some(Kind::Worksheet));
}

#[test]
fn page_setup_clears_the_selection_and_shows_the_worksheet() {
    let mut h = Harness::new();
    h.settle();
    let id = add(&mut h, RegionKind::plot());
    select(&mut h, &[id]);
    h.command(CommandId::ViewProperties);
    h.command(CommandId::PropertiesShow(PropertiesTab::Block));
    assert_eq!(visible(&h.app.state), Some(Kind::Plot));
    h.command(CommandId::DocPageSetup);
    assert!(h.sheet().canvas.selection.is_empty());
    assert_eq!(visible(&h.app.state), Some(Kind::Worksheet));
}

#[test]
fn several_blocks_of_different_kinds_have_no_block_tab() {
    let mut h = Harness::new();
    h.settle();
    let plot = add(&mut h, RegionKind::plot());
    select(&mut h, &[F, plot]);
    assert_eq!(wanted(&h.app.state), None);
    // Several math blocks together do: one set of settings for all.
    let other = add(&mut h, RegionKind::math("zq := 2"));
    select(&mut h, &[F, other]);
    assert_eq!(wanted(&h.app.state), Some(Kind::Math));
}

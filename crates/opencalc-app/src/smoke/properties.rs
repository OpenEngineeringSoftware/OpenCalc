//! The Properties side panel: the settings of the selected plot, table, picture or
//! text sit beside the page, not over it.

#![cfg(test)]

use opencalc_core::document::{Point, RegionId, RegionKind};

use super::{Harness, F};
use crate::commands::CommandId;
use crate::panels::properties::{visible, wanted, Kind};

fn add(h: &mut Harness, kind: RegionKind) -> RegionId {
    h.app.state.sheets[0].add(kind, Point::new(40.0, 700.0))
}

#[test]
fn each_selection_gets_its_own_settings_and_a_math_region_gets_none() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.sheets[0].canvas.selection = vec![F];
    h.frame();
    assert_eq!(wanted(&h.app.state), None, "a math region has no panel");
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
        h.app.state.sheets[0].canvas.selection = vec![id];
        h.frame();
        h.frame();
        assert_eq!(wanted(&h.app.state), Some(expect));
    }
}

#[test]
fn the_panel_takes_room_from_the_page_instead_of_covering_it() {
    let mut h = Harness::new();
    h.settle();
    h.frame();
    let wide = h.app.state.viewport.width();
    let id = add(&mut h, RegionKind::plot());
    h.app.state.sheets[0].canvas.selection = vec![id];
    h.frame();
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
fn the_panel_shows_the_worksheet_when_nothing_is_selected() {
    let mut h = Harness::new();
    h.settle();
    h.frame();
    assert_eq!(visible(&h.app.state), None, "closed to start with");
    h.command(CommandId::DocPageSetup);
    assert_eq!(visible(&h.app.state), Some(Kind::Worksheet));
    // Selecting something with settings shows that instead, without closing the panel.
    let id = add(&mut h, RegionKind::plot());
    h.app.state.sheets[0].canvas.selection = vec![id];
    h.frame();
    assert_eq!(visible(&h.app.state), Some(Kind::Plot));
    h.app.state.sheets[0].canvas.selection.clear();
    h.frame();
    assert_eq!(visible(&h.app.state), Some(Kind::Worksheet));
}

#[test]
fn page_setup_clears_the_selection_so_the_worksheet_shows() {
    let mut h = Harness::new();
    h.settle();
    let id = add(&mut h, RegionKind::plot());
    h.app.state.sheets[0].canvas.selection = vec![id];
    h.frame();
    assert_eq!(visible(&h.app.state), Some(Kind::Plot));
    h.command(CommandId::DocPageSetup);
    assert!(h.sheet().canvas.selection.is_empty());
    assert_eq!(visible(&h.app.state), Some(Kind::Worksheet));
}

#[test]
fn a_closed_panel_stays_closed_until_something_else_is_selected() {
    let mut h = Harness::new();
    h.settle();
    let a = add(&mut h, RegionKind::plot());
    h.app.state.sheets[0].canvas.selection = vec![a];
    h.frame();
    assert!(h.app.state.properties_open, "selecting a plot opens it");
    h.command(CommandId::ViewProperties);
    for _ in 0..3 {
        h.frame();
    }
    assert!(
        !h.app.state.properties_open,
        "closing it sticks while the same plot is selected"
    );
    let b = add(&mut h, RegionKind::table());
    h.app.state.sheets[0].canvas.selection = vec![b];
    h.frame();
    assert!(
        h.app.state.properties_open,
        "a different thing with settings opens it again"
    );
}

#[test]
fn a_math_region_alone_does_not_open_the_panel() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.sheets[0].canvas.selection = vec![F];
    h.frame();
    h.frame();
    assert!(!h.app.state.properties_open);
}

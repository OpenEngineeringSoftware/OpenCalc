//! Ribbon first (`docs/UI_STRUCTURE.md`): selecting a block brings up its tab on the ribbon,
//! which holds its settings; the right pane only lists problems; a table's cells are typed
//! on the page.

#![cfg(test)]

use eframe::egui::{Event, Key, Modifiers};
use opencalc_core::document::{Point, RegionId, RegionKind, ShapeKind};

use super::{Harness, F};
use crate::commands::CommandId;
use crate::ribbon::Context;

fn add(h: &mut Harness, kind: RegionKind) -> RegionId {
    h.app.state.sheets[0].add(kind, Point::new(40.0, 700.0))
}

fn select(h: &mut Harness, ids: &[RegionId]) {
    h.app.state.sheets[0].canvas.selection = ids.to_vec();
    h.frame();
    h.frame();
}

/// The title of the ribbon tab showing.
fn tab(h: &Harness) -> &'static str {
    h.app.ribbon.tabs[h.app.ribbon_state.active_tab].title
}

fn kind(h: &Harness) -> Option<Context> {
    crate::panels::ribbon_host::selected_kind(&h.app.state)
}

#[test]
fn each_kind_of_block_brings_up_its_own_tab_and_its_controls_draw() {
    let mut h = Harness::new();
    h.settle();
    assert_eq!(tab(&h), "Home");
    select(&mut h, &[F]);
    assert_eq!(tab(&h), "Math");
    for (region, title) in [
        (RegionKind::plot(), "Plot"),
        (RegionKind::table(), "Table"),
        (RegionKind::picture(), "Picture"),
        (RegionKind::shape(ShapeKind::Line), "Shape"),
        (
            RegionKind::Text {
                text: "note".into(),
            },
            "Text",
        ),
        (RegionKind::data_box("rev"), "Data box"),
    ] {
        let id = add(&mut h, region);
        select(&mut h, &[id]);
        assert_eq!(tab(&h), title);
    }
    select(&mut h, &[]);
    assert_eq!(tab(&h), "Home", "back to the tab from before");
}

#[test]
fn a_tab_picked_by_hand_stays_until_the_kind_changes() {
    let mut h = Harness::new();
    h.settle();
    select(&mut h, &[F]);
    let draw = h.app.ribbon.tab_titled("Draw").unwrap();
    h.app.ribbon.pick(&mut h.app.ribbon_state, draw);
    let other = add(&mut h, RegionKind::math("zq := 2"));
    select(&mut h, &[F, other]);
    assert_eq!(tab(&h), "Draw", "still maths: the picked tab stays");
    let text = add(&mut h, RegionKind::Text { text: "n".into() });
    select(&mut h, &[text]);
    assert_eq!(tab(&h), "Text");
    select(&mut h, &[]);
    assert_eq!(tab(&h), "Draw");
}

#[test]
fn a_mixed_selection_has_no_tab_and_several_maths_share_one() {
    let mut h = Harness::new();
    h.settle();
    let plot = add(&mut h, RegionKind::plot());
    select(&mut h, &[F, plot]);
    assert_eq!(kind(&h), None);
    let other = add(&mut h, RegionKind::math("zq := 2"));
    select(&mut h, &[F, other]);
    assert_eq!(kind(&h), Some(Context::Math));
    let a = add(&mut h, RegionKind::shape(ShapeKind::Ellipse));
    let b = add(&mut h, RegionKind::shape(ShapeKind::Rectangle));
    select(&mut h, &[a, b]);
    assert_eq!(kind(&h), None, "a shape's settings are for one shape");
}

#[test]
fn every_tab_draws_its_controls_with_its_kind_selected() {
    let mut h = Harness::new();
    h.settle();
    // The ordinary tabs with controls of their own.
    for title in ["Page", "Worksheet", "View"] {
        let i = h.app.ribbon.tab_titled(title).unwrap();
        h.app.ribbon.pick(&mut h.app.ribbon_state, i);
        h.frame();
        assert_eq!(tab(&h), title);
    }
    // Editing a master shows the Master tab, and closing it takes it away.
    h.command(CommandId::PageEditMaster);
    h.frame();
    h.frame();
    assert_eq!(tab(&h), "Master");
    h.command(CommandId::MasterDone);
    h.frame();
    h.frame();
    assert_ne!(tab(&h), "Master");
}

#[test]
fn the_problems_pane_is_closed_at_first_and_takes_room_from_the_page() {
    let mut h = Harness::new();
    h.settle();
    h.app.state.default_layout();
    h.frame();
    assert!(!h.app.state.problems_open, "closed until asked for");
    let wide = h.app.state.viewport.width();
    h.command(CommandId::ViewProblems);
    h.frame();
    let narrow = h.app.state.viewport.width();
    assert!(
        narrow < wide - 200.0,
        "the page is narrower beside the pane: {narrow} against {wide}"
    );
    // Selecting something never changes what the pane shows: it is only problems.
    let plot = add(&mut h, RegionKind::plot());
    select(&mut h, &[plot]);
    assert!(h.app.state.problems_showing());
    h.command(CommandId::ViewProblems);
    h.frame();
    assert!((h.app.state.viewport.width() - wide).abs() < 1.0);
}

fn table_cell(h: &Harness, id: RegionId, row: usize, col: usize) -> String {
    match &h.sheet().doc.region(id).unwrap().kind {
        RegionKind::Table(spec) => spec.rows[row][col].clone(),
        _ => panic!("not a table"),
    }
}

#[test]
fn a_table_is_typed_on_the_page_and_tab_and_enter_move_between_cells() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::InsertTable);
    h.settle();
    let id = h.sheet().canvas.selection[0];
    assert_eq!(
        h.sheet().canvas.editing,
        Some(id),
        "a new table opens for typing"
    );
    assert_eq!(tab(&h), "Table");
    h.frame_with(vec![Event::Text("12".into())]);
    assert_eq!(table_cell(&h, id, 0, 0), "12");
    h.key(Key::Tab, Modifiers::NONE);
    h.frame();
    h.frame_with(vec![Event::Text("3".into())]);
    assert_eq!(table_cell(&h, id, 0, 1), "3", "Tab goes to the next cell");
    h.key(Key::Tab, Modifiers::SHIFT);
    h.frame();
    h.key(Key::Enter, Modifiers::NONE);
    h.frame();
    h.frame_with(vec![Event::Text("4".into())]);
    assert_eq!(table_cell(&h, id, 1, 0), "4", "Enter goes down");
    // Each cell is one undo step.
    h.key(Key::Escape, Modifiers::NONE);
    h.frame();
    assert_eq!(h.sheet().canvas.editing, None);
    h.command(CommandId::EditUndo);
    assert_eq!(table_cell(&h, id, 1, 0), "");
    assert_eq!(table_cell(&h, id, 0, 1), "3");
}

#[test]
fn rows_are_inserted_under_the_cell_being_typed_in() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::InsertTable);
    h.settle();
    let id = h.sheet().canvas.selection[0];
    h.frame_with(vec![Event::Text("top".into())]);
    let rows = |h: &Harness| match &h.sheet().doc.region(id).unwrap().kind {
        RegionKind::Table(spec) => spec.row_count(),
        _ => 0,
    };
    let before = rows(&h);
    h.command(CommandId::TableRowAdd);
    assert_eq!(rows(&h), before + 1);
    assert_eq!(table_cell(&h, id, 0, 0), "top");
    assert_eq!(
        table_cell(&h, id, 1, 0),
        "",
        "the new row is under the first"
    );
    h.command(CommandId::EditUndo);
    assert_eq!(rows(&h), before);
}

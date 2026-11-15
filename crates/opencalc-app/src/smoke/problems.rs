//! What is wrong with a block, said in words: the Properties panel for the selected block
//! and the Check window for the worksheet. The page itself only outlines.

#![cfg(test)]

use opencalc_core::document::{Point, RegionKind};

use super::Harness;
use crate::app::problems::of_block;
use crate::commands::CommandId;

#[test]
fn a_redefined_name_says_which_definition_is_used_and_where_the_other_is() {
    let mut h = Harness::new();
    h.settle();
    let first =
        h.app.state.sheets[0].add(RegionKind::math("Fz := 10 kN"), Point::new(100.0, 900.0));
    let last = h.app.state.sheets[0].add(RegionKind::math("Fz := 25 kN"), Point::new(100.0, 950.0));
    h.app.recalculate();
    h.settle();
    let loser = of_block(&h.app.state, first);
    assert_eq!(loser.len(), 1, "{loser:?}");
    assert!(
        loser[0].text.contains("Fz := 25 kN") && loser[0].text.contains("not"),
        "{loser:?}"
    );
    let winner = of_block(&h.app.state, last);
    assert!(
        winner[0].text.contains("Fz := 10 kN") && winner[0].text.contains("the one used"),
        "{winner:?}"
    );
}

#[test]
fn a_block_outside_the_margins_says_how_far_and_a_tidy_one_says_nothing() {
    let mut h = Harness::new();
    h.settle();
    let out = h.app.state.sheets[0].add(RegionKind::math("Gz := 1"), Point::new(40.0, 900.0));
    let tidy = h.app.state.sheets[0].add(RegionKind::math("Hz := 1"), Point::new(100.0, 950.0));
    h.app.recalculate();
    h.settle();
    let said = of_block(&h.app.state, out);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].text.contains("Outside the page margins") && said[0].text.contains("left margin"),
        "{said:?}"
    );
    assert!(of_block(&h.app.state, tidy).is_empty());
}

#[test]
fn the_check_window_lists_a_block_outside_the_margins_and_the_status_bar_counts_it() {
    let mut h = Harness::new();
    h.settle();
    assert_eq!(h.app.state.problem_counts(), (0, 0));
    h.app.state.sheets[0].add(RegionKind::math("Gz := 1"), Point::new(40.0, 900.0));
    h.app.recalculate();
    h.settle();
    h.command(CommandId::CalcCheck);
    let found = &h.app.state.check.findings;
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("margin"));
    assert_eq!(h.app.state.problem_counts(), (0, 1));
}

#[test]
fn an_error_is_in_the_blocks_problems_too() {
    let mut h = Harness::new();
    h.settle();
    let id = h.app.state.sheets[0].add(RegionKind::math("1 m + 2 s"), Point::new(100.0, 900.0));
    h.app.recalculate();
    h.settle();
    let said = of_block(&h.app.state, id);
    assert_eq!(
        said[0].severity,
        opencalc_core::check::Severity::Error,
        "{said:?}"
    );
}

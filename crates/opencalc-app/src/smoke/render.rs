//! Render view: the page as the export prints it, with none of the working marks, and
//! nothing that can be selected or edited.

#![cfg(test)]

use eframe::egui::Event;
use opencalc_core::document::{Point, RegionKind};

use super::{press, release, Harness};
use crate::commands::CommandId;

#[test]
fn going_to_render_view_lets_go_of_the_selection() {
    let mut h = Harness::new();
    h.settle();
    let id = h.app.state.sheets[0].add(RegionKind::math("a := 1"), Point::new(120.0, 120.0));
    h.app.state.sheets[0].canvas.selection = vec![id];
    h.command(CommandId::ViewRender);
    h.settle();
    assert!(h.app.state.render);
    assert!(h.sheet().canvas.selection.is_empty());
    h.command(CommandId::ViewRender);
    assert!(
        !h.app.state.render,
        "the same button goes back to Draft view"
    );
}

#[test]
fn nothing_can_be_clicked_in_render_view() {
    let mut h = Harness::new();
    h.settle();
    let id = h.app.state.sheets[0].add(RegionKind::math("a := 1"), Point::new(120.0, 120.0));
    h.command(CommandId::ViewRender);
    h.settle();
    let at = h.screen_centre(id);
    h.frame_with(vec![Event::PointerMoved(at)]);
    h.frame_with(vec![press(at)]);
    h.frame_with(vec![release(at)]);
    assert!(h.sheet().canvas.selection.is_empty());
    assert!(h.sheet().doc.region(id).is_some());
}

#[test]
fn render_view_keeps_the_page_count_and_the_view_still_scrolls() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::DocPageAdd);
    h.command(CommandId::ViewRender);
    h.settle();
    assert_eq!(h.app.state.page.1, 2, "both views show the pages");
    h.command(CommandId::GoToPage(0));
    h.settle();
    assert_eq!(h.app.state.page.0, 1);
}

#[test]
fn a_warning_is_on_the_page_in_draft_view_and_not_in_render_view_or_the_export() {
    use crate::export::{render_pages, Source};
    let mut h = Harness::new();
    h.settle();
    h.app.state.sheets[0].add(RegionKind::math("F := 25 kN"), Point::new(420.0, 140.0));
    h.app.recalculate();
    h.settle();
    assert!(
        !h.app.state.output.warnings.is_empty(),
        "F is defined twice"
    );
    // The export draws what Render view draws: the same warning text is left out.
    let doc = h.sheet().doc.clone();
    let units = doc.units().unwrap();
    let output = opencalc_core::eval::evaluate_all(&doc.math_regions(), &doc.plot_inputs(), &units);
    let theme = crate::theme::Theme::paper();
    let mut ink = Vec::new();
    render_pages(
        &Source {
            doc: &doc,
            output: &output,
            theme: &theme,
        },
        1.0,
        |_, _, runs| {
            ink.extend(runs.into_iter().map(|r| r.text));
            Ok(())
        },
    )
    .unwrap();
    assert!(
        !ink.iter().any(|t| t.contains("defined again")),
        "the warning is not printed: {ink:?}"
    );
}

//! The left panel: its tabs, the page pictures, and going to a page.

#![cfg(test)]

use std::time::{Duration, Instant};

use eframe::egui::{Key, Modifiers};
use opencalc_core::document::{Point, RegionKind};

use super::Harness;
use crate::canvas::page::{page_rect, GAP};
use crate::commands::{CommandId, DockTab};

/// A worksheet with something on each of three pages, with the panels open.
fn three_pages() -> Harness {
    let mut h = Harness::new();
    h.settle();
    h.app.state.default_layout();
    let (_, page_h) = h.sheet().doc.page().size();
    for n in 1..=2 {
        h.app.state.sheets[0].add(
            RegionKind::math(&format!("v{n} := {n}")),
            Point::new(120.0, (page_h + GAP) * n as f32 + 120.0),
        );
    }
    h.settle();
    h.frame();
    h
}

#[test]
fn ctrl_f_opens_the_find_tab_and_leaving_it_returns_to_the_pages() {
    let mut h = three_pages();
    assert_eq!(h.app.state.dock_tab, DockTab::Pages);
    h.key(Key::F, Modifiers::COMMAND);
    h.frame();
    assert!(h.app.state.dock_open && h.app.state.find.open);
    assert_eq!(h.app.state.dock_tab, DockTab::Find);
    h.command(CommandId::FindClose);
    assert_eq!(h.app.state.dock_tab, DockTab::Pages);
    assert!(!h.app.state.find.open);
}

#[test]
fn the_pages_tab_gets_a_picture_of_every_page_from_the_background() {
    let h = three_pages();
    let end = Instant::now() + Duration::from_secs(20);
    let mut h = h;
    loop {
        h.frame();
        let sheet = h.sheet();
        let pictures = h.app.state.page_thumbs.pages(&h.ctx, sheet.key, &sheet.doc);
        if pictures.len() == 3 {
            let [w, ht] = pictures[0].size();
            assert!(ht > w, "portrait pages: {w} by {ht}");
            return;
        }
        assert!(
            Instant::now() < end,
            "only {} pictures arrived",
            pictures.len()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn going_to_a_page_scrolls_it_to_the_top_of_the_view() {
    let mut h = three_pages();
    h.command(CommandId::GoToPage(2));
    let sheet = h.sheet();
    let top = sheet.view.doc_to_screen(
        page_rect(&sheet.doc.page(), 2).min,
        h.app.state.viewport.min,
    );
    let gap = top.y - h.app.state.viewport.min.y;
    assert!(
        (gap - 24.0).abs() < 1.0,
        "page 3 sits {gap} px under the top"
    );
}

#[test]
fn going_to_a_page_works_in_draft_view_too() {
    let mut h = three_pages();
    h.command(CommandId::ViewDraftView);
    h.command(CommandId::GoToPage(2));
    // The break line above page 3 is what comes into view, and page 3's content is
    // directly under it.
    let region = h.sheet().doc.regions().last().unwrap().id;
    let y = h.screen_centre(region).y - h.app.state.viewport.min.y;
    assert!(
        y > 0.0 && y < 300.0,
        "page 3's content is near the top: {y}"
    );
}

#[test]
fn the_navigation_command_closes_and_reopens_the_panel() {
    let mut h = three_pages();
    let with = h.app.state.viewport.min.x;
    h.command(CommandId::ViewNavigation);
    assert!(!h.app.state.dock_open);
    assert!(
        h.app.state.viewport.min.x < with - 100.0,
        "the page gets the room back"
    );
    h.command(CommandId::ViewNavigation);
    assert!(h.app.state.dock_open);
}

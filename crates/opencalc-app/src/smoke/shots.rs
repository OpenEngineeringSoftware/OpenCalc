//! Pictures of the whole window, for looking at layout that tests cannot judge.
//! Ignored by default. Run with
//! `OPENCALC_SHOTS=<existing folder> cargo test -p opencalc-app shots -- --ignored`
//! and open the PNG files it writes.

#![cfg(test)]

use eframe::egui::{self, Pos2, RawInput, Rect};

use opencalc_core::document::{HeaderFooter, Point, RegionKind, Section};
use opencalc_core::edit::Edit;

use super::Harness;
use crate::commands::CommandId;
use crate::export::raster::Image;

const WIDTH: f32 = 1280.0;
const HEIGHT: f32 = 780.0;

/// Run a few frames and draw the last one with the software rasteriser.
fn capture(h: &mut Harness) -> Image {
    let mut image = Image::white(WIDTH as usize, HEIGHT as usize);
    for _ in 0..4 {
        h.time += 0.05;
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(WIDTH, HEIGHT))),
            time: Some(h.time),
            ..Default::default()
        };
        let app = &mut h.app;
        app.claim_tab(&h.ctx, &mut input);
        let full = h.ctx.run(input, |ctx| app.frame(ctx));
        h.textures.apply(&full.textures_delta);
        let ppp = full.pixels_per_point;
        let primitives = h.ctx.tessellate(full.shapes, ppp);
        image = Image::white((WIDTH * ppp) as usize, (HEIGHT * ppp) as usize);
        image.draw(&primitives, &h.textures, ppp);
    }
    image
}

fn save(dir: &std::path::Path, name: &str, image: &Image) {
    let bytes = crate::export::png_bytes(image).expect("a PNG");
    std::fs::write(dir.join(format!("{name}.png")), bytes).expect("write the picture");
}

#[test]
#[ignore]
fn window_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    save(&dir, "1-start", &capture(&mut h));
    h.command(CommandId::DocPageSetup);
    save(&dir, "2-worksheet", &capture(&mut h));
    // Headers with a different first page, to see the longest the panel gets.
    h.app.state.sheets[0].edit(Edit::SetHeaders(Box::new(HeaderFooter {
        different_first: true,
        ..HeaderFooter::default()
    })));
    h.settle();
    save(&dir, "3-worksheet-headers", &capture(&mut h));
    let kinds = [
        ("plot", RegionKind::plot()),
        ("table", RegionKind::table()),
        ("picture", RegionKind::picture()),
        (
            "text",
            RegionKind::Text {
                text: "A note".into(),
            },
        ),
    ];
    for (name, kind) in kinds {
        let id = h.app.state.sheets[0].add(kind, Point::new(40.0, 700.0));
        h.app.state.sheets[0].canvas.selection = vec![id];
        save(&dir, &format!("4-{name}"), &capture(&mut h));
    }
    h.app.state.sheets[0].canvas.selection.clear();
    h.command(CommandId::DocSectionBreak);
    save(&dir, "5-section", &capture(&mut h));

    // Several pages: page view, then draft view, of the same worksheet.
    h.app.state.sheets[0].canvas.selection.clear();
    h.command(CommandId::ViewProperties);
    let (_, page_h) = h.sheet().doc.page().size();
    let stride = page_h + crate::canvas::page::GAP;
    for (n, text) in ["p := 1", "q := 2", "r := p + q"].into_iter().enumerate() {
        h.app.state.sheets[0].add(
            RegionKind::math(text),
            Point::new(120.0, stride * (n as f32 + 1.0) + 120.0),
        );
    }
    h.app.state.sheets[0].edit(Edit::SetSections(vec![Section::new("Annex", 2)]));
    h.settle();
    h.command(CommandId::ZoomTo(40));
    save(&dir, "6-pages-page-view", &capture(&mut h));
    h.command(CommandId::ViewDraftView);
    save(&dir, "7-pages-draft-view", &capture(&mut h));
    // Draft view at full size, scrolled to the first break.
    h.command(CommandId::ZoomTo(100));
    h.app.state.sheets[0].view.offset.y = -560.0;
    save(&dir, "8-draft-100", &capture(&mut h));
    // The top of the first page, in each view, at the same size.
    h.command(CommandId::ZoomTo(100));
    h.app.state.sheets[0].view.offset.y = 24.0;
    save(&dir, "9-top-draft", &capture(&mut h));
    h.command(CommandId::ViewPageView);
    h.app.state.sheets[0].view.offset.y = 24.0;
    save(&dir, "9-top-page", &capture(&mut h));
}

/// The two side panels as the app opens them, on a worksheet of several pages.
#[test]
#[ignore]
fn dock_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.app.state.default_layout();
    let (_, page_h) = h.sheet().doc.page().size();
    let stride = page_h + crate::canvas::page::GAP;
    for (n, text) in ["p := 1", "q := 2", "r := p + q"].into_iter().enumerate() {
        h.app.state.sheets[0].add(
            RegionKind::math(text),
            Point::new(120.0, stride * (n as f32 + 1.0) + 120.0),
        );
    }
    h.app.state.sheets[0].edit(Edit::SetSections(vec![Section::new("Annex", 2)]));
    h.settle();
    // Give the background drawing of the page pictures time to finish.
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while std::time::Instant::now() < end {
        h.frame();
        let sheet = h.sheet();
        if h.app
            .state
            .page_thumbs
            .pages(&h.ctx, sheet.key, &sheet.doc)
            .len()
            == 4
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    save(&dir, "10-defaults", &capture(&mut h));
    h.command(CommandId::DocSectionBreak);
    h.command(CommandId::EditFind);
    h.app
        .state
        .apply_find(crate::app::finding::FindCmd::Query("p".into()));
    save(&dir, "11-find-tab", &capture(&mut h));
    h.command(CommandId::ViewFunctions);
    save(&dir, "12-functions-tab", &capture(&mut h));
    // The break between two pages, with the page fitted to the window.
    h.command(CommandId::DockShow(crate::commands::DockTab::Pages));
    h.app.state.sheets[0].canvas.fit_pending = true;
    h.frame();
    h.command(CommandId::GoToPage(1));
    // Scrolled back up so the gap has the end of page 1 above it and page 2 below.
    h.app.state.sheets[0].view.offset.y += 220.0;
    h.app.state.sheets[0].canvas.selection.clear();
    h.app.state.sheets[0].canvas.section = Some(0);
    save(&dir, "13-break-selected", &capture(&mut h));
    h.app.state.sheets[0].canvas.section = None;
    save(&dir, "14-break-unselected", &capture(&mut h));
}

/// A page split at the cursor: before and after pressing Section Break.
#[test]
#[ignore]
fn split_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.app.state.default_layout();
    h.app.state.snap = false;
    h.frame();
    let mut regions: Vec<_> = h
        .sheet()
        .doc
        .regions()
        .iter()
        .map(|r| (r.id, r.pos.y))
        .collect();
    regions.sort_by(|a, b| a.1.total_cmp(&b.1));
    let doc_y = (regions[2].1 + regions[3].1) / 2.0;
    let at = h
        .sheet()
        .view
        .doc_to_screen(egui::pos2(20.0, doc_y), h.app.state.viewport.min);
    h.frame_with(vec![egui::Event::PointerMoved(at)]);
    h.frame_with(vec![super::press(at)]);
    h.frame_with(vec![super::release(at)]);
    save(&dir, "15-cursor-placed", &capture(&mut h));
    h.command(CommandId::DocSectionBreak);
    h.app.state.sheets[0].canvas.section = None;
    h.command(CommandId::ZoomTo(60));
    h.app.state.sheets[0].view.offset.y = 24.0;
    save(&dir, "16-after-break-page", &capture(&mut h));
    // Mid-drag in page view: grab the line and take it up between two blocks.
    let origin = h.app.state.viewport.min;
    let sheet = h.sheet();
    let line = crate::canvas::page::break_y(&sheet.doc.page(), &sheet.doc.sections()[0]);
    let from = sheet.view.doc_to_screen(egui::pos2(60.0, line), origin);
    let to = sheet.view.doc_to_screen(
        egui::pos2(60.0, (regions[1].1 + regions[2].1) / 2.0),
        origin,
    );
    h.frame_with(vec![egui::Event::PointerMoved(from)]);
    h.frame_with(vec![super::press(from)]);
    for step in 1..=8 {
        h.frame_with(vec![egui::Event::PointerMoved(
            from + (to - from) * (step as f32 / 8.0),
        )]);
    }
    save(&dir, "18-dragging-page", &capture(&mut h));
    h.frame_with(vec![super::release(to)]);
    h.command(CommandId::ViewDraftView);
    h.command(CommandId::GoToPage(0));
    save(&dir, "17-after-drag-draft", &capture(&mut h));
}

#[test]
#[ignore]
fn draft_drag_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.app.state.default_layout();
    h.app.state.snap = false;
    h.frame();
    let mut regions: Vec<_> = h
        .sheet()
        .doc
        .regions()
        .iter()
        .map(|r| (r.id, r.pos.y))
        .collect();
    regions.sort_by(|a, b| a.1.total_cmp(&b.1));
    let doc_y = (regions[2].1 + regions[3].1) / 2.0;
    let at = h
        .sheet()
        .view
        .doc_to_screen(egui::pos2(20.0, doc_y), h.app.state.viewport.min);
    h.frame_with(vec![egui::Event::PointerMoved(at)]);
    h.frame_with(vec![super::press(at)]);
    h.frame_with(vec![super::release(at)]);
    h.command(CommandId::DocSectionBreak);
    h.command(CommandId::ViewDraftView);
    h.command(CommandId::GoToPage(0));
    h.command(CommandId::ZoomTo(80));
    h.frame();
    save(&dir, "20-draft-start", &capture(&mut h));
    for (n, doc_y) in [(1, 120.0_f32), (2, 100.0)] {
        let origin = h.app.state.viewport.min;
        let sheet = h.sheet();
        let strip = crate::canvas::page::break_strip(&sheet.view, &sheet.doc.page(), origin, 1);
        let from = egui::pos2(
            strip.left() + 60.0,
            crate::canvas::section_markers::line_y(strip) + 3.0,
        );
        let to = egui::pos2(from.x, from.y - 60.0 * n as f32);
        let _ = doc_y;
        h.frame_with(vec![egui::Event::PointerMoved(from)]);
        h.frame_with(vec![super::press(from)]);
        for step in 1..=8 {
            h.frame_with(vec![egui::Event::PointerMoved(
                from + (to - from) * (step as f32 / 8.0),
            )]);
        }
        save(&dir, &format!("2{n}-draft-drag"), &capture(&mut h));
        h.frame_with(vec![super::release(to)]);
        h.frame();
    }
}

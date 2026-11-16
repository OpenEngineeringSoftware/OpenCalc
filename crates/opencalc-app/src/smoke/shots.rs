//! Pictures of the whole window, for looking at layout that tests cannot judge.
//! Ignored by default. Run with
//! `OPENCALC_SHOTS=<existing folder> cargo test -p opencalc-app shots -- --ignored`
//! and open the PNG files it writes.

#![cfg(test)]

use eframe::egui::{self, Pos2, RawInput, Rect};

use opencalc_core::document::{Point, RegionKind};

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

    // Several pages: draft view, then render view, of the same worksheet.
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
    h.settle();
    h.command(CommandId::ZoomTo(40));
    save(&dir, "6-pages-draft-view", &capture(&mut h));
    h.command(CommandId::ViewRender);
    save(&dir, "7-pages-render-view", &capture(&mut h));
    // The top of the first page, in each view, at the same size.
    h.command(CommandId::ZoomTo(100));
    h.app.state.sheets[0].view.offset.y = 24.0;
    save(&dir, "9-top-render", &capture(&mut h));
    h.command(CommandId::ViewRender);
    h.app.state.sheets[0].view.offset.y = 24.0;
    save(&dir, "9-top-draft", &capture(&mut h));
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
    h.command(CommandId::EditFind);
    h.app
        .state
        .apply_find(crate::app::finding::FindCmd::Query("p".into()));
    save(&dir, "11-find-tab", &capture(&mut h));
    h.command(CommandId::ViewFunctions);
    save(&dir, "12-functions-tab", &capture(&mut h));
    // The gap between two pages, with the page fitted to the window.
    h.command(CommandId::DockShow(crate::commands::DockTab::Pages));
    h.app.state.sheets[0].canvas.fit_pending = true;
    h.frame();
    h.command(CommandId::GoToPage(1));
    // Scrolled back up so the gap has the end of page 1 above it and page 2 below.
    h.app.state.sheets[0].view.offset.y += 220.0;
    h.app.state.sheets[0].canvas.selection.clear();
    save(&dir, "13-page-gap", &capture(&mut h));
}

/// Draft view's notes on blocks: outside the margins, and a name defined twice.
#[test]
#[ignore]
fn note_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.app.state.sheets[0].add(RegionKind::math("F := 25 kN"), Point::new(420.0, 140.0));
    h.app.state.sheets[0].add(RegionKind::math("note := 1"), Point::new(20.0, 400.0));
    h.app.recalculate();
    h.settle();
    save(&dir, "30-notes-draft", &capture(&mut h));
    // Select the stress: what it reads from and what reads it are marked.
    let sigma = h
        .sheet()
        .doc
        .regions()
        .iter()
        .find(|r| matches!(&r.kind, RegionKind::Math(m) if m.source().starts_with("\u{3c3} :=")))
        .map(|r| r.id)
        .expect("the stress region");
    h.app.state.sheets[0].canvas.selection = vec![sigma];
    save(&dir, "32-references", &capture(&mut h));
    // The reasons for one block are in the Properties panel.
    let first = h
        .sheet()
        .doc
        .regions()
        .iter()
        .find(|r| matches!(&r.kind, RegionKind::Math(m) if m.source() == "F := 10 kN"))
        .map(|r| r.id)
        .expect("the first F");
    h.app.state.sheets[0].canvas.selection = vec![first];
    h.app.state.properties_open = true;
    save(&dir, "34-problems-panel", &capture(&mut h));
    // The Math tab of the same block, with the worksheet default a notch off automatic.
    h.command(CommandId::PropertiesShow(
        crate::commands::PropertiesTab::Block,
    ));
    save(&dir, "36-math-tab", &capture(&mut h));
    h.command(CommandId::PropertiesShow(
        crate::commands::PropertiesTab::Worksheet,
    ));
    // The worksheet's problems: the Problems tab of the right panel.
    h.app.state.sheets[0].canvas.selection.clear();
    h.command(CommandId::CalcCheck);
    save(&dir, "35-problems-tab", &capture(&mut h));
    h.command(CommandId::PropertiesShow(
        crate::commands::PropertiesTab::Worksheet,
    ));
    // Nothing selected: the first tab says so.
    h.app.state.sheets[0].canvas.selection.clear();
    h.command(CommandId::PropertiesShow(
        crate::commands::PropertiesTab::Block,
    ));
    save(&dir, "37-no-element", &capture(&mut h));
    // A text block: only its two sides can be pulled.
    let note = h.app.state.sheets[0].add(
        RegionKind::Text {
            text: "A note that wraps to the width of its block.".into(),
        },
        Point::new(420.0, 300.0),
    );
    h.app.state.sheets[0].canvas.selection = vec![note];
    save(&dir, "33-text-handles", &capture(&mut h));
    h.app.state.sheets[0].canvas.selection.clear();
    h.command(CommandId::ViewRender);
    save(&dir, "31-notes-render", &capture(&mut h));
}

/// Fields in text: the tint in Draft view and the Insert value control.
#[test]
#[ignore]
fn field_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.app.state.sheets[0].add(
        RegionKind::math("Q := 23.9576 kW"),
        Point::new(420.0, 140.0),
    );
    let note = h.app.state.sheets[0].add(
        RegionKind::Text {
            text: "The heat required is {Q:2} (from {Q}); {nothing} is not defined.".into(),
        },
        Point::new(420.0, 200.0),
    );
    h.app.recalculate();
    h.settle();
    h.app.state.sheets[0].canvas.selection = vec![note];
    h.app.state.properties_open = true;
    h.command(CommandId::PropertiesShow(
        crate::commands::PropertiesTab::Block,
    ));
    save(&dir, "40-fields", &capture(&mut h));
}

/// A page master in Draft view.
#[test]
#[ignore]
fn master_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    let doc = &mut h.app.state.sheets[0].doc;
    let (edit, id) = doc.add_master_edit("Standard").unwrap();
    doc.apply(edit).unwrap();
    let mut banner = doc.new_region(
        RegionKind::Text {
            text: "{title}".into(),
        },
        Point::new(40.0, 20.0),
    );
    banner.size.w = 714.0;
    banner.fill = Some(opencalc_core::document::Colour::Rgba([58, 58, 58, 255]));
    banner.runs = vec![opencalc_core::document::Run {
        len: 7,
        style: opencalc_core::document::RunStyle {
            colour: Some(opencalc_core::document::Colour::rgb(255, 255, 255)),
            bold: true,
            size: Some(18),
            ..Default::default()
        },
    }];
    let footer = doc.new_region(
        RegionKind::Text {
            text: "Page {page} of {pages}".into(),
        },
        Point::new(330.0, 1070.0),
    );
    let edit = doc.add_to_master_edit(id, vec![banner, footer]).unwrap();
    doc.apply(edit).unwrap();
    let edit = doc.assign_master_edit(0, Some(id)).unwrap();
    doc.apply(edit).unwrap();
    h.app.state.sheets[0].view.zoom = 0.6;
    h.app.state.dock_open = true;
    save(&dir, "50-master", &capture(&mut h));
    // The same master opened for editing: only its blocks, a banner, the panel's note.
    crate::app::dispatch::apply_canvas(
        &mut h.app.state,
        0,
        vec![crate::canvas::CanvasCmd::OpenMaster(id)],
    );
    save(&dir, "51-master-editing", &capture(&mut h));
}

/// A new blank worksheet: the Standard master and the Pages tab.
#[test]
#[ignore]
fn new_sheet_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.command(CommandId::FileNew);
    h.app.state.dock_open = true;
    h.command(CommandId::ViewZoomFit);
    save(&dir, "60-new-sheet", &capture(&mut h));
}

/// The Document data form in the Worksheet tab.
#[test]
#[ignore]
fn document_data_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.command(CommandId::FileNew);
    let mut data = opencalc_core::document::title_block();
    data[0].value = "UK0029939.1410".into();
    data[4].value = "P01".into();
    h.app.state.sheets[1].edit(opencalc_core::edit::Edit::SetProperties(data));
    h.command(CommandId::DocPageSetup);
    save(&dir, "70-document-data", &capture(&mut h));
}

/// A new calculation note, Draft view.
#[test]
#[ignore]
fn calculation_note_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.command(CommandId::FileNewNote);
    h.app.state.dock_open = true;
    h.app.state.sheets[1].view.zoom = 0.62;
    h.app.state.sheets[1].view.offset = egui::vec2(60.0, 20.0);
    save(&dir, "80-note-draft", &capture(&mut h));
    let mut data = h.app.state.sheets[1].doc.properties().to_vec();
    for (p, v) in data.iter_mut().zip([
        "UK0029939.1410",
        "QEHKL AGI Relocation",
        "UK0029939.1410-WSP-KL-02-CA-ME-0002",
        "Preheat Requirement Calculations",
        "P01",
        "SD",
        "JH",
        "14/08/2026",
    ]) {
        p.value = v.into();
    }
    h.app.state.sheets[1].edit(opencalc_core::edit::Edit::SetProperties(data));
    // A data box selected: its settings are in the Element tab.
    let rev_box = h.app.state.sheets[1]
        .doc
        .regions()
        .iter()
        .find(|r| matches!(&r.kind, RegionKind::DataBox(d) if d.name == "rev"))
        .map(|r| r.id)
        .unwrap();
    h.app.state.sheets[1].canvas.selection = vec![rev_box];
    h.app.state.properties_open = true;
    h.command(CommandId::PropertiesShow(
        crate::commands::PropertiesTab::Block,
    ));
    save(&dir, "82-databox-selected", &capture(&mut h));
    h.app.state.sheets[1].canvas.selection.clear();
    h.command(CommandId::ViewRender);
    save(&dir, "81-note-filled-render", &capture(&mut h));
}

/// A data box set to shrink to fit, selected, in the window.
#[test]
#[ignore]
fn shrink_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.command(CommandId::FileNew);
    let sheet = &mut h.app.state.sheets[1];
    let _ = sheet.edit(opencalc_core::edit::Edit::SetProperties(vec![
        opencalc_core::document::Property::new("doc_no", "UK0029939.1410-WSP-KL-02-CA-ME-0002"),
    ]));
    let id = sheet.add(RegionKind::data_box("doc_no"), Point::new(100.0, 100.0));
    sheet.edit(opencalc_core::edit::Edit::SetRegionSize {
        id,
        size: opencalc_core::document::Size::new(345.0, 30.0),
    });
    sheet.edit(opencalc_core::edit::Edit::SetFontStyle {
        id,
        style: opencalc_core::document::FontStyle {
            wrap: false,
            overflow: opencalc_core::document::TextOverflow::Shrink,
            ..Default::default()
        },
    });
    sheet.canvas.selection = vec![id];
    h.app.state.properties_open = true;
    h.command(CommandId::PropertiesShow(
        crate::commands::PropertiesTab::Block,
    ));
    save(&dir, "90-shrink", &capture(&mut h));
}

/// A heading band of a set height with centred text in a custom colour, selected, in the window.
#[test]
#[ignore]
fn height_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.settle();
    h.command(CommandId::FileNew);
    let sheet = &mut h.app.state.sheets[1];
    let id = sheet.add(
        RegionKind::Text {
            text: "HEAT REQUIREMENT".into(),
        },
        Point::new(100.0, 100.0),
    );
    sheet.edit(opencalc_core::edit::Edit::SetRegionSize {
        id,
        size: opencalc_core::document::Size::new(420.0, 70.0),
    });
    sheet.edit(opencalc_core::edit::Edit::SetFontStyle {
        id,
        style: opencalc_core::document::FontStyle {
            align: opencalc_core::document::TextAlign::Centre,
            valign: opencalc_core::document::VerticalAlign::Middle,
            ..Default::default()
        },
    });
    sheet.edit(opencalc_core::edit::Edit::SetRuns {
        id,
        runs: vec![opencalc_core::document::Run {
            len: 16,
            style: opencalc_core::document::RunStyle {
                size: Some(20),
                bold: true,
                colour: Some(opencalc_core::document::Colour::rgb(255, 255, 255)),
                ..Default::default()
            },
        }],
    });
    sheet.edit(opencalc_core::edit::Edit::SetFill {
        id,
        fill: Some(opencalc_core::document::Colour::rgb(0x7B, 0x2D, 0x8E)),
    });
    sheet.canvas.selection = vec![id];
    h.app.state.properties_open = true;
    h.command(CommandId::PropertiesShow(
        crate::commands::PropertiesTab::Block,
    ));
    save(&dir, "91-height", &capture(&mut h));
}

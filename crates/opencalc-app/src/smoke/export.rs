//! Exporting to PDF and PNG: the pictures, the files and the commands.

#![cfg(test)]

use std::path::PathBuf;

use opencalc_core::document::{PageSetup, PaperSize, Point, RegionKind};
use opencalc_core::edit::Edit;
use opencalc_core::eval::{evaluate_all, evaluate_with};

use super::files::{setup, Rig};
use crate::app::filing::Dialog;
use crate::commands::CommandId;
use crate::export::raster::Image;
use crate::export::{pdf_bytes, png_bytes, render_pages, Source};
use crate::sheet::OpenSheet;
use crate::theme::{PaletteKey, Theme};

fn pages(doc: &opencalc_core::document::Worksheet, scale: f32) -> Vec<Image> {
    let output = evaluate_with(&doc.math_regions(), &doc.units().unwrap());
    let theme = Theme::palette(PaletteKey::Neutral);
    let source = Source {
        doc,
        output: &output,
        theme: &theme,
    };
    let mut out = Vec::new();
    render_pages(&source, scale, |_, image, _| {
        out.push(image);
        Ok(())
    })
    .unwrap();
    out
}

fn dark_in(image: &Image, x0: usize, y0: usize, x1: usize, y1: usize) -> usize {
    let mut n = 0;
    for y in y0..y1.min(image.height) {
        for x in x0..x1.min(image.width) {
            let [r, g, b] = image.pixel(x, y);
            if u32::from(r) + u32::from(g) + u32::from(b) < 300 {
                n += 1;
            }
        }
    }
    n
}

fn sheet_with(items: &[(&str, f32, f32)]) -> opencalc_core::document::Worksheet {
    let mut s = OpenSheet::new("t");
    for (src, x, y) in items {
        s.add(RegionKind::math(src), Point::new(*x, *y));
    }
    s.doc
}

#[test]
fn a_page_is_the_paper_size_at_the_resolution_and_white_where_nothing_is() {
    let doc = sheet_with(&[("F := 10 kN", 100.0, 100.0)]);
    let one = pages(&doc, 1.0);
    assert_eq!(one.len(), 1);
    // A4 is 793.7 x 1122.5 document units.
    assert_eq!((one[0].width, one[0].height), (794, 1123));
    let two = pages(&doc, 2.0);
    assert_eq!((two[0].width, two[0].height), (1587, 2245));
    let img = &one[0];
    assert_eq!(img.pixel(0, 0), [255, 255, 255]);
    assert_eq!(img.pixel(793, 1122), [255, 255, 255]);
    // Text is drawn where the region is, and nowhere near the far corner.
    assert!(dark_in(img, 100, 100, 300, 140) > 30, "the text is drawn");
    assert_eq!(dark_in(img, 500, 600, 794, 1123), 0);
    // No editing marks: no grid, no margin box, no page shadow.
    assert_eq!(dark_in(img, 0, 0, 90, 90), 0);
}

#[test]
fn the_page_setup_decides_the_size() {
    let mut doc = sheet_with(&[("a := 1", 40.0, 40.0)]);
    doc.apply(Edit::SetPageSetup(PageSetup {
        paper: PaperSize::Letter,
        landscape: true,
        margin_mm: 20.0,
        ..PageSetup::default()
    }))
    .unwrap();
    let p = pages(&doc, 1.0);
    assert_eq!((p[0].width, p[0].height), (1056, 816));
}

#[test]
fn content_below_the_first_page_goes_on_the_next_one_at_the_same_place() {
    // Page 2 starts at 1122.5 + 24 = 1146.5; this is 100 below its top.
    let doc = sheet_with(&[("a := 1", 100.0, 100.0), ("b := 2", 100.0, 1246.0)]);
    let p = pages(&doc, 1.0);
    assert_eq!(p.len(), 2);
    assert!(dark_in(&p[0], 100, 100, 300, 140) > 10);
    assert_eq!(
        dark_in(&p[0], 0, 400, 794, 1123),
        0,
        "nothing else on page 1"
    );
    assert!(
        dark_in(&p[1], 100, 95, 300, 140) > 10,
        "b at the same place on page 2"
    );
    assert_eq!(dark_in(&p[1], 0, 400, 794, 1123), 0);
}

#[test]
fn results_and_errors_are_printed_as_on_screen() {
    let doc = sheet_with(&[("x := 2 m", 100.0, 100.0), ("x =", 100.0, 200.0)]);
    let p = pages(&doc, 1.0);
    // The evaluation region draws its answer, so it is wider than "x =" alone.
    let answer = dark_in(&p[0], 140, 195, 300, 240);
    assert!(
        answer > 20,
        "the answer is drawn after the equals sign: {answer}"
    );
    // An error is drawn in the error colour.
    let bad = sheet_with(&[("y := 1 m + 2 s", 100.0, 100.0)]);
    let p = pages(&bad, 1.0);
    let red = (0..1123)
        .flat_map(|y| (0..794).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let [r, g, b] = p[0].pixel(x, y);
            r > 150 && g < 100 && b < 100
        })
        .count();
    assert!(red > 10, "the error underline and message are red: {red}");
}

#[test]
fn a_long_error_message_wraps_inside_the_margin_instead_of_running_off_the_page() {
    let doc = sheet_with(&[("q := 1 kN + 1 m / (1 s^2)", 420.0, 100.0)]);
    let p = pages(&doc, 1.0);
    let img = &p[0];
    // The right margin is at 794 - 76 = 718; a little slack for the last glyph.
    assert_eq!(
        dark_in(img, 730, 0, 794, 1123),
        0,
        "nothing past the margin"
    );
    // And it took more than one line to say it.
    let rows: Vec<usize> = (90..400)
        .filter(|y| dark_in(img, 420, *y, 720, *y + 1) > 0)
        .collect();
    let (first, last) = (rows[0], *rows.last().unwrap());
    assert!(
        last - first > 28,
        "the message spans several lines: {first}..{last}"
    );
}

#[test]
fn png_files_decode_to_the_same_pixels() {
    let doc = sheet_with(&[("F := 10 kN", 100.0, 100.0)]);
    let img = &pages(&doc, 1.0)[0];
    let bytes = png_bytes(img).unwrap();
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes))
        .read_info()
        .unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!(
        (info.width as usize, info.height as usize),
        (img.width, img.height)
    );
    assert_eq!(&buf[..info.buffer_size()], img.rgb().as_slice());
}

#[test]
fn a_pdf_has_a_page_for_each_page_at_the_paper_size_in_points() {
    let doc = sheet_with(&[("a := 1", 100.0, 100.0), ("b := 2", 100.0, 1246.0)]);
    let output = evaluate_with(&doc.math_regions(), &doc.units().unwrap());
    let theme = Theme::palette(PaletteKey::Neutral);
    let source = Source {
        doc: &doc,
        output: &output,
        theme: &theme,
    };
    let pdf = pdf_bytes(&source, 0.5).unwrap();
    let text = String::from_utf8_lossy(&pdf);
    assert!(pdf.starts_with(b"%PDF-1.4"));
    assert!(text.contains("/Count 2"));
    assert!(
        text.contains("/MediaBox [0 0 595.28 841.89]"),
        "A4 in points"
    );
    assert!(text.contains("/Width 397 /Height 561"), "half resolution");
}

#[test]
fn a_worksheet_too_long_to_export_says_so() {
    let doc = sheet_with(&[("a := 1", 100.0, 300_000.0)]);
    let output = Default::default();
    let theme = Theme::palette(PaletteKey::Neutral);
    let source = Source {
        doc: &doc,
        output: &output,
        theme: &theme,
    };
    let err = render_pages(&source, 0.1, |_, _, _| Ok(())).unwrap_err();
    assert!(err.contains("at most 200"), "{err}");
}

// ---- through the app ----------------------------------------------------------

fn rig(name: &str) -> Rig {
    let mut t = setup(name, crate::app::AppState::new(PaletteKey::Neutral));
    t.h.app.export_shrink = 0.25;
    t.type_into_active("F := 10 kN");
    t
}

/// What the status bar says (a success is a note there, not a dialog).
fn notice(t: &Rig) -> String {
    assert!(t.state().dialog.is_none(), "{:?}", t.state().dialog);
    t.state()
        .notice
        .clone()
        .map(|(text, _)| text)
        .unwrap_or_default()
}

fn message(t: &Rig) -> String {
    match &t.state().dialog {
        Some(Dialog::Message { title, text }) => format!("{title}: {text}"),
        other => panic!("expected a message, found {other:?}"),
    }
}

#[test]
fn exporting_writes_the_file_names_it_and_leaves_the_worksheet_alone() {
    let mut t = rig("export_pdf");
    let revision = t.state().sheets[0].doc.revision();
    let target = t.dir.join("out.pdf");
    t.answer_export(Some(target.clone()));
    t.run(CommandId::FileExportPdf);
    let bytes = std::fs::read(&target).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.4"));
    assert!(notice(&t).contains("Exported"), "{}", notice(&t));
    assert_eq!(
        t.state().sheets[0].doc.revision(),
        revision,
        "no edit was made"
    );
    assert!(t.state().sheets[0].dirty(), "exporting does not save");

    // PNG, and a name without an extension gets one.
    t.run(CommandId::DialogOk);
    t.answer_export(Some(t.dir.join("pic")));
    t.run(CommandId::FileExportPng);
    let png = std::fs::read(t.dir.join("pic.png")).unwrap();
    assert!(png.starts_with(b"\x89PNG"));
}

#[test]
fn a_long_worksheet_exports_numbered_png_files() {
    let mut t = rig("export_pages");
    t.type_into_active("b := 2");
    // Move the second region onto the second page.
    let id = t.state().sheets[0].doc.regions()[1].id;
    t.h.app.state.sheets[0].edit(Edit::MoveRegions {
        moves: vec![(id, Point::new(100.0, 1300.0))],
    });
    t.answer_export(Some(t.dir.join("sheet.png")));
    t.run(CommandId::FileExportPng);
    assert!(t.dir.join("sheet-1.png").exists() && t.dir.join("sheet-2.png").exists());
    assert!(!t.dir.join("sheet.png").exists());
    assert!(notice(&t).contains("2 pages"), "{}", notice(&t));
}

#[test]
fn a_cancelled_or_failed_export_changes_nothing_and_reports() {
    let mut t = rig("export_fail");
    t.answer_export(None);
    t.run(CommandId::FileExportPdf);
    assert!(t.state().dialog.is_none());

    t.answer_export(Some(t.dir.join("no_such_folder").join("x.pdf")));
    t.run(CommandId::FileExportPdf);
    let m = message(&t);
    assert!(m.contains("Could not export") && m.contains("x.pdf"), "{m}");
    assert_eq!(std::fs::read_dir(&t.dir).unwrap().count(), 0);
}

#[test]
fn the_export_commands_need_a_worksheet() {
    let mut t = rig("export_home");
    t.run(CommandId::TabHome);
    let r = t.h.app.registry();
    assert!(!r.allows(CommandId::FileExportPdf) && !r.allows(CommandId::FileExportPng));
    let _: Option<PathBuf> = None;
}

/// Renders the worksheet named by `OPENCALC_RENDER_IN` to PNGs in `OPENCALC_EXPORT_DIR`
/// (`page-1.png`, ...), to look at by eye.
#[test]
#[ignore = "writes files for a human to look at"]
fn render_a_file() {
    let dir = std::env::var("OPENCALC_EXPORT_DIR").expect("OPENCALC_EXPORT_DIR");
    let input = std::env::var("OPENCALC_RENDER_IN").expect("OPENCALC_RENDER_IN");
    let bytes = opencalc_core::persist::read_limited(std::path::Path::new(&input)).unwrap();
    let doc = opencalc_core::persist::load_bytes(&bytes)
        .unwrap()
        .worksheet;
    let output = evaluate_all(
        &doc.math_regions(),
        &doc.plot_inputs(),
        &doc.units().unwrap(),
    );
    let theme = Theme::palette(PaletteKey::Neutral);
    let source = Source {
        doc: &doc,
        output: &output,
        theme: &theme,
    };
    render_pages(&source, 1.5, |k, image, _| {
        std::fs::write(
            format!("{dir}/page-{}.png", k + 1),
            png_bytes(&image).unwrap(),
        )
        .map_err(|e| e.to_string())
    })
    .unwrap();
}

/// Writes the example worksheet as a PNG and a PDF to the folder in
/// `OPENCALC_EXPORT_DIR`, to look at by eye.
#[test]
#[ignore = "writes files for a human to look at"]
fn write_the_example_export() {
    let dir = std::env::var("OPENCALC_EXPORT_DIR").expect("OPENCALC_EXPORT_DIR");
    let sheet = OpenSheet::sample();
    let output = evaluate_all(
        &sheet.doc.math_regions(),
        &sheet.doc.plot_inputs(),
        &sheet.doc.units().unwrap(),
    );
    let theme = Theme::palette(PaletteKey::Neutral);
    let source = Source {
        doc: &sheet.doc,
        output: &output,
        theme: &theme,
    };
    render_pages(&source, 2.0, |k, image, _| {
        std::fs::write(
            format!("{dir}/example-{}.png", k + 1),
            png_bytes(&image).unwrap(),
        )
        .map_err(|e| e.to_string())
    })
    .unwrap();
    std::fs::write(
        format!("{dir}/example.pdf"),
        pdf_bytes(&source, 2.0).unwrap(),
    )
    .unwrap();
}

#[test]
fn the_text_of_the_worksheet_is_in_the_pdf_for_selecting_and_searching() {
    let doc = sheet_with(&[("F := 10 kN", 100.0, 100.0), ("x := 2 m", 100.0, 200.0)]);
    let output = evaluate_with(&doc.math_regions(), &doc.units().unwrap());
    let theme = Theme::palette(PaletteKey::Neutral);
    let source = Source {
        doc: &doc,
        output: &output,
        theme: &theme,
    };
    let mut seen = Vec::new();
    render_pages(&source, 0.5, |_, _, text| {
        seen = text;
        Ok(())
    })
    .unwrap();
    let words: Vec<&str> = seen.iter().map(|r| r.text.as_str()).collect();
    let all = words.join(" ");
    for part in ["F", "10", "kN", "x", "2", "m"] {
        assert!(words.iter().any(|w| w.trim() == part), "{part} in {all}");
    }
    // Reading order: the first region before the second.
    let at = |needle: &str| words.iter().position(|w| w.trim() == needle).unwrap();
    assert!(at("kN") < at("m"), "{all}");
    for r in &seen {
        assert!(r.x >= 0.0 && r.baseline > 0.0 && r.baseline < 1123.0 && r.width > 0.0);
        assert!(r.text.chars().all(|c| !c.is_control()));
    }
    // And the file carries it.
    let pdf = pdf_bytes(&source, 0.5).unwrap();
    assert!(String::from_utf8_lossy(&pdf).contains(" Tj ET"));
}

#[test]
fn exporting_results_that_are_out_of_date_asks_first() {
    let mut t = rig("export_stale");
    // Let the calculation of the opening worksheet land first: a slow machine may not
    // have finished it, and the notice waits until nothing is in flight.
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while t.state().calc.applied != t.state().calc.revision && std::time::Instant::now() < end {
        std::thread::sleep(std::time::Duration::from_millis(10));
        t.h.frame();
    }
    t.h.app.state.live_recalc = false;
    t.type_into_active("b := 2");
    assert!(t.state().results_stale() && t.state().stale_notice());
    let target = t.dir.join("late.pdf");
    t.answer_export(Some(target.clone()));
    t.run(CommandId::FileExportPdf);
    assert!(
        matches!(t.state().dialog, Some(Dialog::StaleExport(_))),
        "asked, and wrote nothing"
    );
    assert!(!target.exists());

    t.run(CommandId::DialogCancel);
    assert!(t.state().dialog.is_none() && !target.exists());

    // Recalculating instead brings the numbers up to date; nothing is exported.
    t.run(CommandId::FileExportPdf);
    t.run(CommandId::DialogRecalculate);
    for _ in 0..40 {
        t.h.frame();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(!t.state().results_stale() && !target.exists());

    // Exporting what is shown goes ahead.
    t.type_into_active("c := 3");
    t.answer_export(Some(target.clone()));
    t.run(CommandId::FileExportPdf);
    t.run(CommandId::DialogExportAnyway);
    assert!(std::fs::read(&target).unwrap().starts_with(b"%PDF-1.4"));
    assert!(notice(&t).contains("Exported"), "{}", notice(&t));
}

#[test]
fn up_to_date_results_export_without_asking() {
    let mut t = rig("export_fresh");
    assert!(!t.state().stale_notice());
    t.answer_export(Some(t.dir.join("fresh.pdf")));
    t.run(CommandId::FileExportPdf);
    assert!(notice(&t).contains("Exported"), "{}", notice(&t));
}

/// Fields in text: what the export prints for `{name}`.
mod fields {
    use super::*;
    use opencalc_core::document::Worksheet;

    fn printed(doc: &Worksheet) -> String {
        let output = evaluate_all(
            &doc.math_regions(),
            &doc.plot_inputs(),
            &doc.units().unwrap(),
        );
        let theme = Theme::palette(PaletteKey::Neutral);
        let source = Source {
            doc,
            output: &output,
            theme: &theme,
        };
        let mut text = String::new();
        render_pages(&source, 1.0, |_, _, runs| {
            text = runs
                .iter()
                .map(|r| r.text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            Ok(())
        })
        .unwrap();
        text
    }

    fn sheet(blocks: &[(&str, bool)]) -> Worksheet {
        let mut doc = Worksheet::new("t");
        for (n, (src, is_text)) in blocks.iter().enumerate() {
            let kind = if *is_text {
                RegionKind::Text {
                    text: (*src).into(),
                }
            } else {
                RegionKind::math(src)
            };
            let r = doc.new_region(kind, Point::new(100.0, 100.0 + 60.0 * n as f32));
            doc.apply(Edit::InsertRegions {
                regions: vec![(n, r)],
            })
            .unwrap();
        }
        doc
    }

    #[test]
    fn a_field_prints_the_value_with_its_unit_and_follows_the_input() {
        let mut doc = sheet(&[("F := 12.5 kN", false), ("Load {F} (about {F:0,N}).", true)]);
        let text = printed(&doc);
        assert!(text.contains("Load 12.5 kN (about 12500 N)."), "{text}");
        let id = doc.regions()[0].id;
        doc.apply(Edit::SetMathSource {
            id,
            source: "F := 20 kN".into(),
        })
        .unwrap();
        assert!(printed(&doc).contains("Load 20 kN (about 20000 N)."));
    }

    #[test]
    fn a_field_with_no_value_prints_as_typed_and_other_braces_are_left_alone() {
        let doc = sheet(&[("See {missing} and {1, 2}.", true)]);
        assert!(printed(&doc).contains("See {missing} and {1, 2}."));
    }

    #[test]
    fn the_fields_keep_the_styling_of_the_text_around_them() {
        let mut doc = sheet(&[("a := 1", false), ("x {a} y", true)]);
        let id = doc.regions()[1].id;
        let bold = opencalc_core::document::Run {
            len: 5,
            style: opencalc_core::document::RunStyle {
                bold: true,
                ..Default::default()
            },
        };
        doc.apply(Edit::SetRuns {
            id,
            runs: vec![bold],
        })
        .unwrap();
        assert!(printed(&doc).contains("x 1 y"));
    }

    /// The text each page printed, one string per page.
    pub(super) fn per_page(doc: &Worksheet) -> Vec<String> {
        let output = evaluate_all(
            &doc.math_regions(),
            &doc.plot_inputs(),
            &doc.units().unwrap(),
        );
        let theme = Theme::palette(PaletteKey::Neutral);
        let source = Source {
            doc,
            output: &output,
            theme: &theme,
        };
        let mut pages = Vec::new();
        render_pages(&source, 1.0, |_, _, runs| {
            pages.push(
                runs.iter()
                    .map(|r| r.text.as_str())
                    .collect::<Vec<_>>()
                    .join(
                        "
",
                    ),
            );
            Ok(())
        })
        .unwrap();
        pages
    }

    #[test]
    fn a_master_prints_behind_the_pages_that_use_it_with_their_own_page_numbers() {
        let mut doc = sheet(&[("rev := 3", false), ("Body {page}/{pages}", true)]);
        doc.apply(Edit::SetPages(3)).unwrap();
        let (edit, id) = doc.add_master_edit("Standard").unwrap();
        doc.apply(edit).unwrap();
        let footer = doc.new_region(
            RegionKind::Text {
                text: "{title}: page {page} of {pages}, rev {rev}".into(),
            },
            Point::new(100.0, 1000.0),
        );
        let edit = doc.add_to_master_edit(id, vec![footer]).unwrap();
        doc.apply(edit).unwrap();
        for page in [0, 1] {
            let edit = doc.assign_master_edit(page, Some(id)).unwrap();
            doc.apply(edit).unwrap();
        }
        let pages = per_page(&doc);
        assert_eq!(pages.len(), 3);
        assert!(pages[0].contains("t: page 1 of 3, rev 3"), "{}", pages[0]);
        assert!(pages[1].contains("t: page 2 of 3, rev 3"), "{}", pages[1]);
        assert!(
            !pages[2].contains("page 3"),
            "the third page uses no master"
        );
        // a block of the page itself is on the page its top is on
        assert!(pages[0].contains("Body 1/3"), "{}", pages[0]);
    }

    #[test]
    fn a_new_worksheet_prints_its_page_number_from_the_standard_master_on_every_page() {
        let mut doc = Worksheet::new("t");
        doc.add_standard_master();
        doc.apply(Edit::SetPages(2)).unwrap();
        let pages = per_page(&doc);
        assert_eq!(pages.len(), 2);
        assert!(pages[0].contains("Page 1 of 2"), "{}", pages[0]);
        assert!(pages[1].contains("Page 2 of 2"), "{}", pages[1]);
    }

    #[test]
    fn a_text_value_is_shown_without_its_quotes() {
        let doc = sheet(&[("rev := \"P01\"", false), ("Revision {rev}.", true)]);
        let text = printed(&doc);
        assert!(text.contains("Revision P01."), "{text}");
    }
}

mod document_data {
    use super::fields::per_page;
    use super::*;
    use opencalc_core::document::{Property, Worksheet};

    #[test]
    fn document_data_shows_on_the_master_and_the_page_and_an_empty_one_is_blank_in_print() {
        let mut doc = Worksheet::new("Heat");
        doc.add_standard_master();
        let (edit, id) = doc.add_master_edit("Title").unwrap();
        doc.apply(edit).unwrap();
        let footer = doc.new_region(
            RegionKind::Text {
                text: "Rev {rev} / {checked_by}.".into(),
            },
            Point::new(100.0, 1000.0),
        );
        let edit = doc.add_to_master_edit(id, vec![footer]).unwrap();
        doc.apply(edit).unwrap();
        let edit = doc.assign_master_to_all_edit(Some(id)).unwrap();
        doc.apply(edit).unwrap();
        let body = doc.new_region(
            RegionKind::Text {
                text: "Prepared by {rev}".into(),
            },
            Point::new(100.0, 100.0),
        );
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, body)],
        })
        .unwrap();
        doc.apply(Edit::SetProperties(vec![
            Property::new("rev", "P01"),
            Property::new("checked_by", ""),
        ]))
        .unwrap();
        let pages = per_page(&doc);
        assert!(pages[0].contains("Rev P01 / ."), "{}", pages[0]);
        assert!(pages[0].contains("Prepared by P01"), "{}", pages[0]);
        // changing the data changes both places
        doc.apply(Edit::SetProperties(vec![
            Property::new("rev", "P02"),
            Property::new("checked_by", "JH"),
        ]))
        .unwrap();
        let pages = per_page(&doc);
        assert!(pages[0].contains("Rev P02 / JH."), "{}", pages[0]);
        assert!(pages[0].contains("Prepared by P02"));
    }
}

mod alignment {
    use super::*;
    use opencalc_core::document::{FontStyle, TextAlign, Worksheet};

    /// Where "Hi" is printed (its left edge and width) in a 400 wide block of the alignment.
    fn printed_at(align: TextAlign) -> (f32, f32) {
        let mut doc = Worksheet::new("t");
        let mut block = doc.new_region(
            RegionKind::Text { text: "Hi".into() },
            Point::new(100.0, 100.0),
        );
        block.size.w = 400.0;
        block.style = FontStyle {
            align,
            ..FontStyle::default()
        };
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, block)],
        })
        .unwrap();
        let output = evaluate_all(
            &doc.math_regions(),
            &doc.plot_inputs(),
            &doc.units().unwrap(),
        );
        let theme = Theme::palette(PaletteKey::Neutral);
        let source = Source {
            doc: &doc,
            output: &output,
            theme: &theme,
        };
        let mut found = (0.0, 0.0);
        render_pages(&source, 1.0, |_, _, runs| {
            let run = runs.iter().find(|r| r.text == "Hi").expect("the text");
            found = (run.x, run.width);
            Ok(())
        })
        .unwrap();
        found
    }

    #[test]
    fn text_sits_at_the_left_the_middle_or_the_right_of_its_block() {
        let (left, width) = printed_at(TextAlign::Left);
        let (centre, _) = printed_at(TextAlign::Centre);
        let (right, _) = printed_at(TextAlign::Right);
        // the block spans x = 100 to 500, with 6 of padding each side
        assert!((left - 106.0).abs() < 1.5, "{left}");
        assert!(
            (centre + width / 2.0 - 300.0).abs() < 2.0,
            "{centre} {width}"
        );
        assert!((right + width - 494.0).abs() < 2.0, "{right} {width}");
    }
}

mod text_height {
    use super::*;
    use opencalc_core::document::{FontStyle, Size, VerticalAlign, Worksheet};

    /// The baseline of "Hi" in a text block at y = 100, of `height` (1: as tall as its text).
    fn baseline(height: f32, valign: VerticalAlign) -> f32 {
        let mut doc = Worksheet::new("t");
        let mut block = doc.new_region(
            RegionKind::Text { text: "Hi".into() },
            Point::new(100.0, 100.0),
        );
        block.size = Size::new(400.0, height);
        block.style = FontStyle {
            valign,
            ..FontStyle::default()
        };
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, block)],
        })
        .unwrap();
        let output = evaluate_all(
            &doc.math_regions(),
            &doc.plot_inputs(),
            &doc.units().unwrap(),
        );
        let theme = Theme::palette(PaletteKey::Neutral);
        let source = Source {
            doc: &doc,
            output: &output,
            theme: &theme,
        };
        let mut found = 0.0;
        render_pages(&source, 1.0, |_, _, runs| {
            found = runs
                .iter()
                .find(|r| r.text == "Hi")
                .expect("the text")
                .baseline;
            Ok(())
        })
        .unwrap();
        found
    }

    #[test]
    fn text_sits_at_the_top_middle_or_bottom_of_a_block_of_a_set_height() {
        let auto = baseline(1.0, VerticalAlign::Top);
        // a block no taller than its text keeps the text where it was, whatever the setting
        assert!((baseline(1.0, VerticalAlign::Bottom) - auto).abs() < 0.5);
        assert!((baseline(10.0, VerticalAlign::Bottom) - auto).abs() < 0.5);
        // in a 200 tall block the text drops by the spare room, a half or all of it
        let top = baseline(200.0, VerticalAlign::Top);
        let middle = baseline(200.0, VerticalAlign::Middle);
        let bottom = baseline(200.0, VerticalAlign::Bottom);
        assert!((top - auto).abs() < 0.5, "{top} {auto}");
        assert!(middle > top + 60.0, "{middle} {top}");
        assert!(
            (bottom - top) > 1.8 * (middle - top) - 1.0,
            "{bottom} {middle} {top}"
        );
        assert!(bottom < 100.0 + 200.0, "inside the block: {bottom}");
    }
}

mod worksheet_units {
    use super::fields::per_page;
    use super::*;
    use opencalc_core::document::Worksheet;
    use opencalc_core::unit_define::define_unit;

    #[test]
    fn a_unit_the_worksheet_defines_can_be_the_unit_a_value_is_shown_in() {
        let mut doc = Worksheet::new("t");
        let scmh = define_unit("scmh", "1 m^3 / hr", &[], None).unwrap();
        doc.apply(Edit::SetCustomUnits(vec![scmh])).unwrap();
        for (n, (kind, text)) in [
            (RegionKind::math("V := 5390 scmh"), None),
            (
                RegionKind::Text {
                    text: String::new(),
                },
                Some("Flow {V:scmh}, or {V:m^3/hr}, or {V:0,m^3/s}."),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let kind = match text {
                Some(t) => RegionKind::Text { text: t.into() },
                None => kind,
            };
            let r = doc.new_region(kind, Point::new(100.0, 100.0 + 60.0 * n as f32));
            doc.apply(Edit::InsertRegions {
                regions: vec![(n, r)],
            })
            .unwrap();
        }
        let page = &per_page(&doc)[0];
        // (the default box wraps the sentence: it is read with its lines joined)
        let words = page.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            words.contains("Flow 5390 scmh, or 5390 m^3/hr, or 1 m^3/s."),
            "{page}"
        );
    }
}

mod logo {
    use super::*;
    use opencalc_core::document::{PictureSpec, Worksheet};

    fn png_file(w: u32, h: u32, rgb: [u8; 3]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let data: Vec<u8> = (0..w * h).flat_map(|_| rgb).collect();
        e.write_header().unwrap().write_image_data(&data).unwrap();
        out
    }

    #[test]
    fn a_picture_on_a_master_is_a_logo_on_every_page_at_its_place() {
        let mut doc = Worksheet::new("t");
        let (edit, id) = doc.add_master_edit("Logo").unwrap();
        doc.apply(edit).unwrap();
        let spec = PictureSpec::from_png("logo.png", png_file(40, 20, [0, 0, 0])).unwrap();
        let mut logo = doc.new_region(RegionKind::Picture(Box::new(spec)), Point::new(600.0, 30.0));
        logo.size = opencalc_core::document::Size::new(120.0, 60.0);
        let edit = doc.add_to_master_edit(id, vec![logo]).unwrap();
        doc.apply(edit).unwrap();
        let edit = doc.assign_master_to_all_edit(Some(id)).unwrap();
        doc.apply(edit).unwrap();
        doc.apply(Edit::SetPages(2)).unwrap();
        let images = pages(&doc, 1.0);
        assert_eq!(images.len(), 2);
        for image in &images {
            // the picture is 120 wide and (fitted, not stretched) 60 tall, at x 600, y 30
            assert!(dark_in(image, 600, 30, 720, 90) > 6000, "the logo is there");
            assert_eq!(
                dark_in(image, 100, 400, 300, 600),
                0,
                "and nothing elsewhere"
            );
        }
    }
}

mod overflow {
    use super::*;
    use opencalc_core::document::{FontStyle, TextOverflow, Worksheet};

    /// The text printed for a 120 wide block holding a long sentence.
    fn printed(style: FontStyle) -> Vec<String> {
        let mut doc = Worksheet::new("t");
        let mut block = doc.new_region(
            RegionKind::Text {
                text: "A sentence that is much too long for its small block.".into(),
            },
            Point::new(100.0, 100.0),
        );
        block.size.w = 120.0;
        block.style = style;
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, block)],
        })
        .unwrap();
        let output = evaluate_all(
            &doc.math_regions(),
            &doc.plot_inputs(),
            &doc.units().unwrap(),
        );
        let theme = Theme::palette(PaletteKey::Neutral);
        let source = Source {
            doc: &doc,
            output: &output,
            theme: &theme,
        };
        let mut lines = Vec::new();
        render_pages(&source, 1.0, |_, _, runs| {
            lines = runs.iter().map(|r| r.text.clone()).collect();
            Ok(())
        })
        .unwrap();
        lines
    }

    #[test]
    fn a_block_that_does_not_wrap_is_one_line_cut_or_ended_with_an_ellipsis() {
        let wrapped = printed(FontStyle::default());
        assert!(wrapped.len() > 2, "{wrapped:?}");
        let cut = printed(FontStyle {
            wrap: false,
            ..FontStyle::default()
        });
        assert_eq!(cut.len(), 1, "{cut:?}");
        assert!(
            cut[0].starts_with("A sentence") && !cut[0].ends_with('…'),
            "{cut:?}"
        );
        assert!(cut[0].len() < 30, "it stops at the edge: {cut:?}");
        let dots = printed(FontStyle {
            wrap: false,
            overflow: TextOverflow::Ellipsis,
            ..FontStyle::default()
        });
        assert_eq!(dots.len(), 1);
        assert!(dots[0].ends_with('…'), "{dots:?}");
    }

    #[test]
    fn text_that_fits_is_the_same_whatever_the_options() {
        let mut doc = Worksheet::new("t");
        let short = doc.new_region(
            RegionKind::Text {
                text: "Fits".into(),
            },
            Point::new(100.0, 100.0),
        );
        let mut short = short;
        short.size.w = 200.0;
        short.style = FontStyle {
            wrap: false,
            overflow: TextOverflow::Ellipsis,
            ..FontStyle::default()
        };
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, short)],
        })
        .unwrap();
        assert!(per_page_text(&doc).contains("Fits") && !per_page_text(&doc).contains('…'));
    }

    /// The printed lines of a long sentence in a block `width` wide, as (text, font size).
    fn printed_with_size(style: FontStyle, width: f32) -> Vec<(String, f32)> {
        let mut doc = Worksheet::new("t");
        let mut block = doc.new_region(
            RegionKind::Text {
                text: "A sentence that is much too long for its small block.".into(),
            },
            Point::new(100.0, 100.0),
        );
        block.size.w = width;
        block.style = style;
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, block)],
        })
        .unwrap();
        let output = evaluate_all(
            &doc.math_regions(),
            &doc.plot_inputs(),
            &doc.units().unwrap(),
        );
        let theme = Theme::palette(PaletteKey::Neutral);
        let source = Source {
            doc: &doc,
            output: &output,
            theme: &theme,
        };
        let mut lines = Vec::new();
        render_pages(&source, 1.0, |_, _, runs| {
            lines = runs.iter().map(|r| (r.text.clone(), r.size)).collect();
            Ok(())
        })
        .unwrap();
        lines
    }

    #[test]
    fn a_line_set_to_shrink_gets_smaller_to_fit_down_to_half_and_then_ends_in_an_ellipsis() {
        let shrink = FontStyle {
            wrap: false,
            overflow: TextOverflow::Shrink,
            ..FontStyle::default()
        };
        let normal = printed_with_size(
            FontStyle {
                wrap: false,
                ..FontStyle::default()
            },
            220.0,
        )[0]
        .1;
        // a little too long: the whole sentence, one line, smaller
        let fitted = printed_with_size(shrink, 220.0);
        assert_eq!(fitted.len(), 1, "{fitted:?}");
        assert!(fitted[0].0.ends_with("small block."), "{fitted:?}");
        assert!(
            fitted[0].1 < normal * 0.9 && fitted[0].1 >= normal * 0.5,
            "{} vs {normal}",
            fitted[0].1
        );
        // much too long: it stops at half size and the rest is an ellipsis
        let extreme = printed_with_size(shrink, 80.0);
        assert!(extreme[0].0.ends_with('…'), "{extreme:?}");
        assert!(
            (extreme[0].1 - normal * 0.5).abs() < 0.6,
            "{} vs {normal}",
            extreme[0].1
        );
        // text that fits is left at its size
        let fits = printed_with_size(shrink, 600.0);
        assert!((fits[0].1 - normal).abs() < 0.01 && fits[0].0.ends_with("block."));
    }

    /// A shrinking line that can fit by shrinking to at least half size never ends in an
    /// ellipsis, whatever the width or the pixel scale.
    #[test]
    fn shrink_to_fit_fits_at_any_width_and_pixel_scale_it_can() {
        let shrink = FontStyle {
            wrap: false,
            overflow: TextOverflow::Shrink,
            ..FontStyle::default()
        };
        // the sentence is about 330 wide at full size, so 190 or more can be reached by shrinking
        for scale in [1.0_f32, 0.62] {
            for width in (190..330).step_by(35) {
                let lines = shrunk_lines(shrink, width as f32, scale);
                assert_eq!(lines.len(), 1, "{width} at {scale}: {lines:?}");
                assert!(!lines[0].ends_with('…'), "{width} at {scale}: {lines:?}");
                assert!(lines[0].ends_with("small block."), "{width} at {scale}");
            }
        }
    }

    /// The data box of the heat calculation's Document No., set to shrink to fit.
    #[test]
    fn a_data_box_set_to_shrink_shows_its_whole_value_smaller_not_an_ellipsis() {
        use opencalc_core::document::Property;
        let mut doc = Worksheet::new("t");
        doc.apply(Edit::SetProperties(vec![Property::new(
            "doc_no",
            "UK0029939.1410-WSP-KL-02-CA-ME-0002",
        )]))
        .unwrap();
        let mut block = doc.new_region(RegionKind::data_box("doc_no"), Point::new(100.0, 100.0));
        block.size.w = 345.0;
        block.style = FontStyle {
            wrap: false,
            overflow: TextOverflow::Shrink,
            ..FontStyle::default()
        };
        if let RegionKind::DataBox(spec) = &mut block.kind {
            spec.label = "Document No.".into();
            spec.label_width = 110.0;
        }
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, block)],
        })
        .unwrap();
        for scale in [1.0_f32, 0.62, 1.5] {
            let output = evaluate_all(
                &doc.math_regions(),
                &doc.plot_inputs(),
                &doc.units().unwrap(),
            );
            let theme = Theme::palette(PaletteKey::Neutral);
            let source = Source {
                doc: &doc,
                output: &output,
                theme: &theme,
            };
            let mut shown = Vec::new();
            render_pages(&source, scale, |_, _, runs| {
                shown = runs.iter().map(|r| (r.text.clone(), r.size)).collect();
                Ok(())
            })
            .unwrap();
            let value = shown
                .iter()
                .find(|(t, _)| t.contains("UK0029939"))
                .expect("the value");
            assert!(value.0.ends_with("0002"), "{scale}: {shown:?}");
            assert!(
                value.1 < 13.0,
                "it is smaller than the normal 13: {scale}: {}",
                value.1
            );
        }
    }

    fn shrunk_lines(style: FontStyle, width: f32, scale: f32) -> Vec<String> {
        let mut doc = Worksheet::new("t");
        let mut block = doc.new_region(
            RegionKind::Text {
                text: "A sentence that is much too long for its small block.".into(),
            },
            Point::new(100.0, 100.0),
        );
        block.size.w = width;
        block.style = style;
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, block)],
        })
        .unwrap();
        let output = evaluate_all(
            &doc.math_regions(),
            &doc.plot_inputs(),
            &doc.units().unwrap(),
        );
        let theme = Theme::palette(PaletteKey::Neutral);
        let source = Source {
            doc: &doc,
            output: &output,
            theme: &theme,
        };
        let mut lines = Vec::new();
        render_pages(&source, scale, |_, _, runs| {
            lines = runs.iter().map(|r| r.text.clone()).collect();
            Ok(())
        })
        .unwrap();
        lines
    }

    fn per_page_text(doc: &Worksheet) -> String {
        super::fields::per_page(doc).join("\n")
    }
}

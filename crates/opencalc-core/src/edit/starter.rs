//! A ready-made starting point: the calculation note. A page master with a banner and a
//! footer that read the document data, the title-block data itself, and a Project Details
//! section on the first page with a box for each piece. A person types the data once in the
//! Worksheet tab, or in these boxes' source, and writes the calculation below.

use crate::document::{
    title_block, Colour, MasterId, Point, Region, RegionKind, Run, RunStyle, ShapeKind, Size,
    Worksheet,
};
use crate::edit::Edit;

/// The banner's colour and the heading bars'.
const DARK: Colour = Colour::Rgba([58, 58, 58, 255]);
/// How tall the banner rectangle is, in document units.
const BANNER_HEIGHT: f32 = 84.0;
const RED: Colour = Colour::Rgba([237, 28, 36, 255]);
/// Text colours: grey and white.
const GREY: Colour = Colour::rgb(0x75, 0x75, 0x75);
const WHITE: Colour = Colour::rgb(255, 255, 255);

/// One stretch of styled text, as `(text, style)`.
type Part<'a> = (&'a str, RunStyle);

fn style(size: Option<u8>, colour: Option<Colour>, bold: bool) -> RunStyle {
    RunStyle {
        size,
        colour,
        bold,
        ..RunStyle::default()
    }
}

impl Worksheet {
    fn styled(&mut self, parts: &[Part], at: Point, width: f32, fill: Option<Colour>) -> Region {
        let text: String = parts.iter().map(|(t, _)| *t).collect();
        let mut region = self.new_region(RegionKind::Text { text }, at);
        region.size.w = width;
        region.fill = fill;
        region.runs = parts
            .iter()
            .map(|(t, s)| Run {
                len: t.chars().count() as u32,
                style: *s,
            })
            .collect();
        region
    }

    /// A data box for `name` with its label: one line, ending in an ellipsis when too long.
    fn data_box(&mut self, name: &str, label: &str, at: Point, width: f32) -> Region {
        let mut region = self.new_region(RegionKind::data_box(name), at);
        if let RegionKind::DataBox(spec) = &mut region.kind {
            spec.label = label.to_owned();
        }
        region.size.w = width;
        region.style.wrap = false;
        region.style.overflow = crate::document::TextOverflow::Ellipsis;
        region
    }

    /// A filled rectangle with no outline.
    fn banner_rectangle(&mut self, at: Point, width: f32, height: f32) -> Region {
        let mut region = self.new_region(RegionKind::shape(ShapeKind::Rectangle), at);
        region.size = Size::new(width, height);
        if let RegionKind::Shape(spec) = &mut region.kind {
            spec.fill = Some(DARK);
            spec.stroke = None;
        }
        region
    }

    fn heading_bar(&mut self, title: &str, at: Point, width: f32) -> Region {
        let part: Part = (title, style(Some(11), Some(WHITE), true));
        self.styled(&[part], at, width, Some(RED))
    }

    /// Make this worksheet a calculation note (see the module's description). It leaves the
    /// page setup alone and lays everything out inside its margins.
    pub fn add_calculation_note(&mut self) {
        let (page_w, page_h) = self.page.size();
        let margin = self.page.margin();
        let width = page_w - 2.0 * margin;
        let _ = self.apply(Edit::SetProperties(title_block()));
        let master = self.note_master(margin, width, page_h);
        if let Some(id) = master {
            if let Ok(edit) = self.assign_master_to_all_edit(Some(id)) {
                let _ = self.apply(edit);
            }
        }
        let page = self.note_page(margin, width);
        let regions: Vec<(usize, Region)> = page.into_iter().enumerate().collect();
        let _ = self.apply(Edit::InsertRegions { regions });
    }

    /// The master: a dark banner with the project and the title, and a grey footer.
    fn note_master(&mut self, margin: f32, width: f32, page_h: f32) -> Option<MasterId> {
        let (edit, id) = self.add_master_edit("Calculation note").ok()?;
        self.apply(edit).ok()?;
        let white = |size, bold| style(Some(size), Some(WHITE), bold);
        // The banner is built from plain parts, as a person would: a dark rectangle, and a text
        // block for each line on top of it. Each can be moved, resized or restyled on its own.
        let top = margin * 0.5;
        let mut parts = vec![self.banner_rectangle(Point::new(margin, top), width, BANNER_HEIGHT)];
        let lines = [
            ("{project_name}", white(12, true), 4.0),
            ("{doc_title}", white(20, true), 24.0),
            ("{doc_no}   Rev {rev}", white(8, false), 62.0),
        ];
        for (text, run, down) in lines {
            let at = Point::new(margin + 4.0, top + down);
            parts.push(self.styled(&[(text, run)], at, width - 8.0, None));
        }
        let mut footer = self.styled(
            &[(
                "{doc_no}   Rev {rev}   |   Page {page} of {pages}",
                style(Some(9), Some(GREY), false),
            )],
            Point::new(margin, page_h - margin * 0.5 - 8.0),
            width,
            None,
        );
        footer.style.align = crate::document::TextAlign::Centre;
        parts.push(footer);
        let edit = self.add_to_master_edit(id, parts).ok()?;
        self.apply(edit).ok()?;
        Some(id)
    }

    /// The first page: a Project Details section with a box for each piece of data, then
    /// headings for the calculation and the conclusion.
    fn note_page(&mut self, margin: f32, width: f32) -> Vec<Region> {
        let top = margin * 0.5 + 100.0;
        let half = width / 2.0;
        let box_w = half - 20.0;
        let mut out = vec![self.heading_bar("1. Project Details", Point::new(margin, top), width)];
        let rows: [[(&str, &str); 2]; 4] = [
            [("Project No.", "project_no"), ("Document No.", "doc_no")],
            [
                ("Project Name", "project_name"),
                ("Document Title", "doc_title"),
            ],
            [("Prepared by", "prepared_by"), ("Checked", "checked_by")],
            [("Revision", "rev"), ("Date", "date_issued")],
        ];
        for (n, row) in rows.iter().enumerate() {
            let y = top + 36.0 + n as f32 * 34.0;
            for (side, (label, name)) in row.iter().enumerate() {
                let x = margin + 12.0 + side as f32 * half;
                out.push(self.data_box(name, label, Point::new(x, y), box_w));
            }
        }
        let calc = top + 36.0 + 4.0 * 34.0 + 24.0;
        out.push(self.heading_bar("2. Calculations", Point::new(margin, calc), width));
        let hint = self.styled(
            &[(
                "Write the calculation here. Click, type an equation such as  P := 19 bar  and press Enter; results update as you type.",
                RunStyle {
                    italic: true,
                    colour: Some(GREY),
                    ..RunStyle::default()
                },
            )],
            Point::new(margin + 12.0, calc + 34.0),
            width - 24.0,
            None,
        );
        out.push(hint);
        out.push(self.heading_bar("3. Conclusion", Point::new(margin, calc + 420.0), width));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calculation_note_has_its_master_data_and_first_page() {
        let mut w = Worksheet::new("Note");
        w.add_calculation_note();
        assert_eq!(w.masters().len(), 1);
        assert_eq!(
            w.masters()[0].regions.len(),
            5,
            "banner rectangle, three lines, footer"
        );
        assert_eq!(w.master_of_page(0).unwrap().name, "Calculation note");
        assert_eq!(w.master_of_page(9).unwrap().name, "Calculation note");
        assert_eq!(w.properties().len(), 8);
        assert!(w.regions().len() >= 11, "bars, boxes and the hint");
        let boxes = w
            .regions()
            .iter()
            .filter(|r| matches!(r.kind, RegionKind::DataBox(_)))
            .count();
        assert_eq!(boxes, 8, "a data box for each piece of the title block");
        let (page_w, _) = w.page().size();
        for r in w.regions() {
            assert!(r.pos.x >= w.page().margin() - 0.1);
            assert!(r.pos.x + r.size.w <= page_w - w.page().margin() + 0.1);
        }
    }

    #[test]
    fn it_fits_other_papers_and_saves_and_loads() {
        for landscape in [false, true] {
            let mut w = Worksheet::new("Note");
            let setup = crate::document::PageSetup {
                landscape,
                ..w.page()
            };
            w.apply(Edit::SetPageSetup(setup)).unwrap();
            w.add_calculation_note();
            let back = crate::persist::load_bytes(&crate::persist::save_bytes(&w).unwrap())
                .unwrap()
                .worksheet;
            assert_eq!(back, w);
        }
    }
}

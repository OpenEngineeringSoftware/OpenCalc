//! Draft view's layout: pages run on one after another with the unused space cut out.
//!
//! In page view a page is a whole sheet of paper and pages sit apart with a gap. Draft
//! view is for working: each page keeps only the part that holds content, and the next
//! page starts directly under a break line. Region positions in the document do not
//! change. Each page's slice of the document is shifted up as a whole, so inside a page
//! everything keeps its place and its distance from its neighbours.
//!
//! Document y is turned into "flat" y (the straight line the screen is drawn from) by
//! this shift, and back. Pure geometry, so it is tested without a window.

use std::sync::Arc;

use eframe::egui::Rect;
use opencalc_core::document::{PageSetup, Region, Section};

use super::adapt::{rect_of, Sizes};
use super::page::{break_y, GAP};

/// The height of the break line between two pages, in document units.
pub const BREAK: f32 = GAP;
/// The least a page's slice shows, so an empty page is still a place to work.
const MIN_SLICE: f32 = 160.0;
/// Space kept under the lowest region of a page before the break.
const PAD: f32 = 16.0;
/// Blank room under the last page's content, to add more.
const TAIL: f32 = 200.0;
/// Space kept above the highest region of a page, under the break.
const TOP_PAD: f32 = 12.0;

/// The part of the document that shows for one page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slice {
    /// Document y where the slice starts and ends.
    pub start: f32,
    pub end: f32,
    /// Flat y where it starts.
    pub flat: f32,
}

impl Slice {
    fn flat_end(&self) -> f32 {
        self.flat + (self.end - self.start)
    }
}

/// All the pages' slices, in order. Cheap to clone.
#[derive(Clone, Debug, PartialEq)]
pub struct Flow {
    slices: Arc<[Slice]>,
}

/// Which page (from 0) holds a region whose top is at `y`. The gap under a page
/// belongs to that page.
fn owner(y: f32, stride: f32, pages: usize) -> usize {
    if y <= 0.0 || !y.is_finite() {
        return 0;
    }
    ((y / stride).floor() as usize).min(pages - 1)
}

impl Flow {
    /// The slices for `pages` pages (at least one) holding `regions`.
    pub fn build(
        setup: &PageSetup,
        regions: &[Region],
        sizes: &Sizes,
        sections: &[Section],
        pages: usize,
    ) -> Flow {
        let pages = pages.max(1);
        let stride = setup.size().1 + GAP;
        let margin = setup.margin();
        let mut top = vec![f32::INFINITY; pages];
        let mut bottom = vec![f32::NEG_INFINITY; pages];
        for r in regions {
            let rect = rect_of(r, sizes);
            let k = owner(rect.min.y, stride, pages);
            top[k] = top[k].min(rect.min.y);
            bottom[k] = bottom[k].max(rect.max.y);
        }
        let mut slices = Vec::with_capacity(pages);
        let mut flat = 0.0_f32;
        for k in 0..pages {
            // The first page is whole: it shows from the top of the paper, so nothing
            // is cropped and moving a block never changes where it starts. A page after
            // a break shows from its first content, or from where its top margin would
            // end if that is higher.
            let page_top = k as f32 * stride;
            let start = if k == 0 {
                page_top
            } else {
                (page_top + margin).min(top[k]) - TOP_PAD
            };
            let pad = if k + 1 == pages { TAIL } else { PAD };
            // A page that a break follows ends at the break's line, wherever it was put.
            // (A break with no place of its own, or none, ends a little under the
            // lowest block.)
            let end = match sections
                .iter()
                .find(|s| s.start_page == k + 1 && s.at.is_some())
            {
                // The line is where the page ends, however little is above it.
                Some(s) => break_y(setup, s),
                None if bottom[k].is_finite() => (bottom[k] + pad).max(start + MIN_SLICE),
                None => start + MIN_SLICE,
            };
            slices.push(Slice { start, end, flat });
            flat += (end - start) + BREAK;
        }
        Flow {
            slices: slices.into(),
        }
    }

    pub fn len(&self) -> usize {
        self.slices.len()
    }

    pub fn slice(&self, k: usize) -> Option<&Slice> {
        self.slices.get(k)
    }

    /// Flat y of the bottom of the last page.
    pub fn height(&self) -> f32 {
        self.slices.last().map_or(0.0, Slice::flat_end)
    }

    /// The flat y range of the break line above page `k`.
    pub fn break_above(&self, k: usize) -> Option<(f32, f32)> {
        let s = self.slices.get(k)?;
        Some((s.flat - BREAK, s.flat))
    }

    /// Document y to flat y. A y before the first slice or past the end of one stays
    /// with the nearest slice above it, so nothing is ever lost.
    pub fn to_flat(&self, y: f32) -> f32 {
        let s = self
            .slices
            .iter()
            .rev()
            .find(|s| s.start <= y)
            .unwrap_or(&self.slices[0]);
        s.flat + (y - s.start)
    }

    /// Flat y back to document y, the other way round.
    pub fn to_doc(&self, flat: f32) -> f32 {
        let s = self
            .slices
            .iter()
            .rev()
            .find(|s| s.flat <= flat)
            .unwrap_or(&self.slices[0]);
        s.start + (flat - s.flat)
    }

    /// A document rectangle's flat counterpart.
    pub fn rect_to_flat(&self, r: Rect) -> Rect {
        Rect::from_min_max(
            eframe::egui::pos2(r.min.x, self.to_flat(r.min.y)),
            eframe::egui::pos2(r.max.x, self.to_flat(r.max.y)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencalc_core::document::{Point, RegionKind, Section, Worksheet};
    use opencalc_core::edit::Edit;

    fn doc_with(ys: &[f32]) -> Worksheet {
        let mut doc = Worksheet::new("t");
        for (n, y) in ys.iter().enumerate() {
            let r = doc.new_region(RegionKind::math("a := 1"), Point::new(100.0, *y));
            doc.apply(Edit::InsertRegions {
                regions: vec![(n, r)],
            })
            .unwrap();
        }
        doc
    }

    fn flow(doc: &Worksheet, pages: usize) -> Flow {
        // Regions' own sizes are fine: the sizes map is empty, so `rect_of` falls back.
        Flow::build(&doc.page(), doc.regions(), &Sizes::new(), &[], pages)
    }

    #[test]
    fn the_first_page_is_whole_and_leaves_room_to_add() {
        let doc = doc_with(&[100.0]);
        let f = flow(&doc, 1);
        let s = f.slice(0).unwrap();
        assert_eq!(s.flat, 0.0);
        assert_eq!(s.start, 0.0, "from the top of the paper");
        assert!(s.end > 100.0 + TAIL - 1.0, "room under the last region");
        // Moving the first block changes nothing about where the page starts.
        let g = flow(&doc_with(&[300.0]), 1);
        assert_eq!(g.slice(0).unwrap().start, 0.0);
    }

    #[test]
    fn a_page_after_a_break_starts_at_its_content() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let margin = PageSetup::default().margin();
        let f = flow(&doc_with(&[100.0, stride + margin + 200.0]), 2);
        let s = f.slice(1).unwrap();
        assert!((s.start - (stride + margin - TOP_PAD)).abs() < 0.01);
        let f = flow(&doc_with(&[100.0, stride + 20.0]), 2);
        assert!(f.slice(1).unwrap().start <= stride + 20.0 - TOP_PAD + 0.01);
    }

    #[test]
    fn a_page_a_break_follows_ends_at_the_break_line_wherever_it_is() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let doc = doc_with(&[100.0, stride + 120.0]);
        let setup = doc.page();
        let mut brk = Section::new("", 1);
        for at in [150.0, 400.0] {
            brk.at = Some(at);
            let f = Flow::build(&setup, doc.regions(), &Sizes::new(), &[brk.clone()], 2);
            let end = f.slice(0).unwrap().end;
            assert!(
                (end - (setup.margin() + at)).abs() < 0.01,
                "the page ends at the line, not under the last block: {end}"
            );
        }
    }

    #[test]
    fn a_break_with_no_place_leaves_the_page_ending_under_its_content() {
        let (_, h) = PageSetup::default().size();
        let doc = doc_with(&[100.0, h + GAP + 120.0]);
        let brk = Section::new("", 1);
        let f = Flow::build(&doc.page(), doc.regions(), &Sizes::new(), &[brk], 2);
        assert!(f.slice(0).unwrap().end < h / 2.0);
    }

    #[test]
    fn the_unused_end_of_a_page_is_cut_and_the_next_page_follows_the_break() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let doc = doc_with(&[100.0, stride + 120.0]);
        let f = flow(&doc, 2);
        let (a, b) = (f.slice(0).unwrap(), f.slice(1).unwrap());
        assert!(
            a.end < h / 2.0,
            "page 1 stops near its content, not at the paper's end"
        );
        // Page 2 starts at the break and its first region sits near the top of it.
        assert!((b.flat - (a.flat + (a.end - a.start) + BREAK)).abs() < 0.01);
        let first = f.to_flat(stride + 120.0);
        assert!(first - b.flat < 120.0, "{first} against {}", b.flat);
        assert!(f.height() < 2.0 * h, "much shorter than two whole pages");
    }

    #[test]
    fn flat_and_document_y_are_inverse_inside_every_slice() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let doc = doc_with(&[100.0, stride + 140.0, 2.0 * stride + 90.0]);
        let f = flow(&doc, 3);
        // Only positions inside a slice: the unused end of a page has no place on the
        // screen, so it has nothing to come back from.
        for y in [
            0.0,
            50.0,
            150.0,
            stride + 140.0,
            stride + 200.0,
            2.0 * stride + 100.0,
        ] {
            let back = f.to_doc(f.to_flat(y));
            assert!((back - y).abs() < 0.01, "{y} came back as {back}");
        }
    }

    #[test]
    fn distances_inside_a_page_do_not_change() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let f = flow(&doc_with(&[100.0, stride + 120.0, stride + 220.0]), 2);
        let d = f.to_flat(stride + 220.0) - f.to_flat(stride + 120.0);
        assert!((d - 100.0).abs() < 0.01);
    }

    #[test]
    fn a_page_with_nothing_on_it_still_has_room() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let f = flow(&doc_with(&[100.0]), 3);
        for k in 1..3 {
            let s = f.slice(k).unwrap();
            assert!(s.end - s.start >= MIN_SLICE, "page {k}");
            let expect = k as f32 * stride + PageSetup::default().margin() - TOP_PAD;
            assert!((s.start - expect).abs() < 0.01);
        }
    }

    #[test]
    fn content_above_the_top_margin_is_not_cut_off() {
        let f = flow(&doc_with(&[20.0]), 1);
        assert!(f.slice(0).unwrap().start <= 20.0);
        assert!(f.to_flat(20.0) >= 20.0 - 0.01);
    }
}

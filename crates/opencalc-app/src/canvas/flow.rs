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
use super::page::{break_y, text_height, GAP};

/// The height of the break line between two pages, in document units.
pub const BREAK: f32 = GAP;
/// Space kept under the lowest region of the last page.
const PAD: f32 = 16.0;
/// Space shown above a page's top margin, under the break.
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
        let mut bottom = vec![f32::NEG_INFINITY; pages];
        for r in regions {
            let rect = rect_of(r, sizes);
            let k = owner(rect.min.y, stride, pages);
            bottom[k] = bottom[k].max(rect.max.y);
        }
        let mut slices = Vec::with_capacity(pages);
        let mut flat = 0.0_f32;
        for (k, &lowest) in bottom.iter().enumerate() {
            // Where a page starts and ends depends only on the page and its break, never
            // on where the blocks are, so moving a block moves nothing else. The first
            // page is whole, from the top of the paper; a page after a break starts a
            // little above its top margin, where the text begins.
            let page_top = k as f32 * stride;
            let start = if k == 0 {
                page_top
            } else {
                page_top + margin - TOP_PAD
            };
            // A page a break follows ends at the break's line; any other ends at the foot
            // of its text area (the last also has room under its lowest block).
            let foot = page_top + margin + text_height(setup);
            let end = match sections.iter().find(|s| s.start_page == k + 1) {
                Some(s) => break_y(setup, s),
                None if k + 1 == pages && lowest.is_finite() => foot.max(lowest + PAD),
                None => foot,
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

    /// Document y to flat y. A y before the first slice stays with it. A y in the part
    /// of the document that is cut out (under a page's break line, before the next
    /// page's first row) is drawn at the top of the next page, so nothing is ever
    /// hidden.
    pub fn to_flat(&self, y: f32) -> f32 {
        let k = self.slices.iter().rposition(|s| s.start <= y).unwrap_or(0);
        let s = &self.slices[k];
        if y > s.end {
            if let Some(next) = self.slices.get(k + 1) {
                return next.flat;
            }
        }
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

    /// Where document y `y` is after the pointer has moved it `dy` on the screen (in
    /// document units): the move is made in flat space, so a block follows the pointer
    /// across a break line and lands on the page under it, never in the cut-out part.
    pub fn shift(&self, y: f32, dy: f32) -> f32 {
        let f = self.to_flat(y) + dy;
        let k = self.slices.iter().rposition(|s| s.flat <= f).unwrap_or(0);
        let s = &self.slices[k];
        if f - s.flat > s.end - s.start {
            // On the break strip: the upper half is the line itself, the lower half
            // runs on into the next page from its first row.
            let below_half = f - (s.flat + (s.end - s.start)) >= BREAK / 2.0;
            return match self.slices.get(k + 1) {
                Some(n) if below_half => n.start + (f - (n.flat - BREAK / 2.0)),
                _ => s.end,
            };
        }
        s.start + (f - s.flat)
    }

    /// A document rectangle's flat counterpart: the same size, where its top is drawn.
    pub fn rect_to_flat(&self, r: Rect) -> Rect {
        let top = self.to_flat(r.min.y);
        Rect::from_min_size(eframe::egui::pos2(r.min.x, top), r.size())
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
    fn the_first_page_is_whole_and_no_block_moves_the_layout() {
        let f = flow(&doc_with(&[100.0]), 1);
        let s = f.slice(0).unwrap();
        assert_eq!(s.flat, 0.0);
        assert_eq!(s.start, 0.0, "from the top of the paper");
        for ys in [vec![300.0], vec![20.0, 700.0], vec![]] {
            let g = flow(&doc_with(&ys), 1);
            assert_eq!(g.slice(0).unwrap().end, s.end, "{ys:?}");
        }
    }

    #[test]
    fn moving_blocks_on_any_page_changes_no_slice() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let mut brk = Section::new("", 1);
        brk.at = Some(300.0);
        let build = |ys: &[f32]| {
            let doc = doc_with(ys);
            let f = Flow::build(&doc.page(), doc.regions(), &Sizes::new(), &[brk.clone()], 2);
            (0..2)
                .map(|k| {
                    let s = f.slice(k).unwrap();
                    (s.start, s.end, s.flat)
                })
                .collect::<Vec<_>>()
        };
        let a = build(&[100.0, stride + 120.0]);
        assert_eq!(a, build(&[130.0, stride + 90.0]));
        assert_eq!(a, build(&[100.0, stride + 20.0, stride + 200.0]));
    }

    #[test]
    fn a_page_after_a_break_starts_a_little_above_its_top_margin() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let margin = PageSetup::default().margin();
        let f = flow(&doc_with(&[100.0, stride + margin + 200.0]), 2);
        let s = f.slice(1).unwrap();
        assert!((s.start - (stride + margin - TOP_PAD)).abs() < 0.01);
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
    fn flat_and_document_y_are_inverse_inside_every_slice() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let doc = doc_with(&[100.0, stride + 140.0, 2.0 * stride + 90.0]);
        let f = flow(&doc, 3);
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
    fn the_last_page_has_room_under_its_lowest_block() {
        let (_, h) = PageSetup::default().size();
        let f = flow(&doc_with(&[h - 20.0]), 1);
        assert!(f.slice(0).unwrap().end > h - 20.0);
    }

    #[test]
    fn what_lies_in_the_cut_out_part_is_drawn_at_the_top_of_the_next_page() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let mut brk = Section::new("", 1);
        brk.at = Some(200.0);
        let doc = doc_with(&[100.0, stride + 120.0]);
        let setup = doc.page();
        let f = Flow::build(&setup, doc.regions(), &Sizes::new(), &[brk], 2);
        let (a, b) = (f.slice(0).unwrap(), f.slice(1).unwrap());
        // Under the line, still on the page above, and above the next page's first row.
        for y in [a.end + 1.0, h - 5.0, h + 10.0, stride + 5.0] {
            assert_eq!(f.to_flat(y), b.flat, "y = {y}");
        }
        assert!(f.to_flat(stride + 120.0) > b.flat);
    }

    #[test]
    fn a_block_moved_across_a_break_lands_under_it() {
        let (_, h) = PageSetup::default().size();
        let stride = h + GAP;
        let mut brk = Section::new("", 1);
        brk.at = Some(200.0);
        let doc = doc_with(&[100.0, stride + 120.0]);
        let setup = doc.page();
        let f = Flow::build(&setup, doc.regions(), &Sizes::new(), &[brk], 2);
        let end = f.slice(0).unwrap().end;
        let b = f.slice(1).unwrap();
        // Moving down by what the screen shows lands on the next page, not in the gap.
        let y = f.shift(end - 20.0, 40.0);
        assert!(y >= b.start && y < b.start + 40.0, "{y}");
        // And on the upper half of the strip it rests on the line, not in the gap.
        assert_eq!(f.shift(end - 20.0, 25.0), end);
        assert_eq!(f.shift(100.0, 25.0), 125.0, "inside a page: plain");
    }
}

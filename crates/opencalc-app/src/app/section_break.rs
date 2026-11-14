//! Putting a section break at the insertion point.
//!
//! A break starts a new page. Everything below the insertion point on its page moves to
//! the top of the new page, the pages after it each move down one, and any breaks
//! after it move with them. Nothing above the insertion point is touched. This is pure
//! arithmetic on positions, so it is tested without a window.

use opencalc_core::document::{PageSetup, Point, Region, RegionId, Section};

use crate::canvas::page::GAP;

/// What inserting a break changes.
#[derive(Debug, PartialEq)]
pub struct Plan {
    /// The page the new section starts on (from 0).
    pub start: usize,
    /// Regions that move, and where to.
    pub moves: Vec<(RegionId, Point)>,
    /// The section list afterwards: the new break, and the later ones moved on a page.
    pub sections: Vec<Section>,
}

/// Which page (from 0) document height `y` falls on; the gap belongs to the page above.
pub fn page_of(setup: &PageSetup, y: f32) -> usize {
    let stride = setup.size().1 + GAP;
    if y.is_finite() && y > 0.0 {
        (y / stride).floor() as usize
    } else {
        0
    }
}

/// The plan for a break at document height `cursor_y`.
pub fn plan(setup: &PageSetup, regions: &[Region], sections: &[Section], cursor_y: f32) -> Plan {
    let stride = setup.size().1 + GAP;
    let k = page_of(setup, cursor_y);
    let start = k + 1;
    // The first region below the cursor on this page lands on the new page's top
    // margin, so what follows the break starts where a page starts. Moving the rest by
    // the same amount keeps every distance, and a whole-grid-step shift keeps them
    // on the grid when the regions were.
    let below = |r: &&Region| r.pos.y >= cursor_y && page_of(setup, r.pos.y) == k;
    let first = regions
        .iter()
        .filter(below)
        .map(|r| r.pos.y)
        .fold(f32::INFINITY, f32::min);
    let lift = if first.is_finite() {
        start as f32 * stride + setup.margin() - first
    } else {
        0.0
    };
    let moves = regions
        .iter()
        .filter_map(|r| {
            let dy = if below(&r) {
                lift
            } else if page_of(setup, r.pos.y) > k {
                stride
            } else {
                return None;
            };
            Some((r.id, Point::new(r.pos.x, r.pos.y + dy)))
        })
        .collect();
    let mut list: Vec<Section> = sections
        .iter()
        .cloned()
        .map(|mut s| {
            if s.start_page > k {
                s.start_page += 1;
            }
            s
        })
        .collect();
    list.push(Section::new("", start));
    Plan {
        start,
        moves,
        sections: opencalc_core::document::sanitised_sections(&list),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencalc_core::document::{RegionKind, Worksheet};
    use opencalc_core::edit::Edit;

    fn sheet(ys: &[f32]) -> (Worksheet, Vec<RegionId>) {
        let mut doc = Worksheet::new("t");
        let mut ids = Vec::new();
        for (n, y) in ys.iter().enumerate() {
            let r = doc.new_region(RegionKind::math("a := 1"), Point::new(100.0, *y));
            ids.push(r.id);
            doc.apply(Edit::InsertRegions {
                regions: vec![(n, r)],
            })
            .unwrap();
        }
        (doc, ids)
    }

    fn stride(doc: &Worksheet) -> f32 {
        doc.page().size().1 + GAP
    }

    fn moved(plan: &Plan, id: RegionId) -> Option<f32> {
        plan.moves.iter().find(|(i, _)| *i == id).map(|(_, p)| p.y)
    }

    #[test]
    fn the_content_below_the_cursor_goes_to_the_top_of_the_new_page_and_the_rest_stays() {
        let (doc, ids) = sheet(&[100.0, 200.0, 300.0]);
        let p = plan(&doc.page(), doc.regions(), &[], 250.0);
        assert_eq!(p.start, 1);
        assert_eq!(moved(&p, ids[0]), None, "above the cursor: untouched");
        assert_eq!(moved(&p, ids[1]), None);
        let top = stride(&doc) + doc.page().margin();
        assert_eq!(
            moved(&p, ids[2]),
            Some(top),
            "first one below: at the margin"
        );
    }

    #[test]
    fn distances_between_the_moved_regions_are_kept() {
        let (doc, ids) = sheet(&[100.0, 300.0, 360.0]);
        let p = plan(&doc.page(), doc.regions(), &[], 200.0);
        let (a, b) = (moved(&p, ids[1]).unwrap(), moved(&p, ids[2]).unwrap());
        assert!((b - a - 60.0).abs() < 0.001);
    }

    #[test]
    fn later_pages_move_down_exactly_one_page() {
        let s = sheet(&[100.0]).0;
        let (_, h) = s.page().size();
        let later = h + GAP + 150.0;
        let (doc, ids) = sheet(&[100.0, 400.0, later]);
        let p = plan(&doc.page(), doc.regions(), &[], 250.0);
        assert_eq!(moved(&p, ids[2]), Some(later + stride(&doc)));
        assert!(
            moved(&p, ids[1]).unwrap() > stride(&doc),
            "page one's tail is on page two"
        );
    }

    #[test]
    fn a_break_at_the_end_of_the_content_just_adds_the_page() {
        let (doc, _) = sheet(&[100.0, 200.0]);
        let p = plan(&doc.page(), doc.regions(), &[], 900.0);
        assert!(p.moves.is_empty());
        assert_eq!(p.sections, vec![Section::new("", 1)]);
    }

    #[test]
    fn breaks_after_the_cursor_move_on_with_their_content_and_earlier_ones_stay() {
        let (doc, _) = sheet(&[100.0]);
        let existing = [Section::new("Early", 1), Section::new("Late", 3)];
        // The cursor is on page two (index 1).
        let y = stride(&doc) + 100.0;
        let p = plan(&doc.page(), doc.regions(), &existing, y);
        let starts: Vec<(&str, usize)> = p
            .sections
            .iter()
            .map(|s| (s.name.as_str(), s.start_page))
            .collect();
        assert_eq!(starts, [("Early", 1), ("", 2), ("Late", 4)]);
    }

    #[test]
    fn a_break_on_a_later_page_starts_the_page_after_it() {
        let (doc, _) = sheet(&[100.0]);
        let y = 2.0 * stride(&doc) + 50.0;
        assert_eq!(plan(&doc.page(), doc.regions(), &[], y).start, 3);
    }

    #[test]
    fn the_gap_belongs_to_the_page_above() {
        let (doc, _) = sheet(&[]);
        let (_, h) = doc.page().size();
        assert_eq!(page_of(&doc.page(), h + 5.0), 0);
        assert_eq!(page_of(&doc.page(), h + GAP + 1.0), 1);
        assert_eq!(page_of(&doc.page(), -10.0), 0);
        assert_eq!(page_of(&doc.page(), f32::NAN), 0);
    }
}

/// The break as the app runs it: from the insertion point, through the command.
#[cfg(test)]
mod command_tests {
    use super::*;
    use crate::app::dispatch::dispatch;
    use crate::app::AppState;
    use crate::commands::CommandId;
    use crate::theme::PaletteKey;
    use eframe::egui::Pos2;
    use opencalc_core::document::RegionKind;
    use opencalc_core::edit::Edit;

    /// A blank worksheet with three blocks one under another on the first page.
    fn three_blocks() -> (AppState, [RegionId; 3]) {
        let mut s = AppState::new(PaletteKey::Neutral);
        let ys = [100.0, 200.0, 300.0];
        let ids = ys.map(|y| s.sheets[0].add(RegionKind::math("a := 1"), Point::new(100.0, y)));
        (s, ids)
    }

    fn y(s: &AppState, id: RegionId) -> f32 {
        s.sheets[0].doc.region(id).unwrap().pos.y
    }

    fn page_top(s: &AppState, page: usize) -> f32 {
        page as f32 * (s.sheets[0].doc.page().size().1 + GAP)
    }

    #[test]
    fn a_break_between_two_blocks_moves_what_is_below_onto_a_new_page() {
        let (mut s, [a, b, c]) = three_blocks();
        // The cursor is between the second and third.
        s.sheets[0].canvas.insert_at = Pos2::new(100.0, 250.0);
        dispatch(&mut s, CommandId::DocSectionBreak);
        let margin = s.sheets[0].doc.page().margin();
        assert_eq!(
            (y(&s, a), y(&s, b)),
            (100.0, 200.0),
            "above the cursor: where they were"
        );
        assert_eq!(
            y(&s, c),
            page_top(&s, 1) + margin,
            "below it: at the top of page two"
        );
        assert_eq!(s.sheets[0].doc.sections().len(), 1);
        assert_eq!(s.sheets[0].doc.sections()[0].start_page, 1);
        assert_eq!(s.sheets[0].canvas.section, Some(0));
    }

    #[test]
    fn it_is_one_undo_step_that_puts_everything_back() {
        let (mut s, [_, _, c]) = three_blocks();
        s.sheets[0].canvas.insert_at = Pos2::new(100.0, 250.0);
        dispatch(&mut s, CommandId::DocSectionBreak);
        dispatch(&mut s, CommandId::EditUndo);
        assert_eq!(y(&s, c), 300.0);
        assert!(s.sheets[0].doc.sections().is_empty());
        dispatch(&mut s, CommandId::EditRedo);
        assert!(y(&s, c) > page_top(&s, 1));
        assert_eq!(s.sheets[0].doc.sections().len(), 1);
    }

    #[test]
    fn a_locked_block_below_the_cursor_moves_with_the_rest() {
        let (mut s, [_, _, c]) = three_blocks();
        s.sheets[0].edit(Edit::SetLocked {
            id: c,
            locked: true,
        });
        s.sheets[0].canvas.insert_at = Pos2::new(100.0, 250.0);
        dispatch(&mut s, CommandId::DocSectionBreak);
        assert!(
            y(&s, c) > page_top(&s, 1),
            "a lock does not hold a block back from the next page"
        );
    }

    #[test]
    fn with_something_selected_the_break_goes_under_it() {
        let (mut s, [a, b, c]) = three_blocks();
        s.sheets[0].canvas.selection = vec![a];
        dispatch(&mut s, CommandId::DocSectionBreak);
        assert_eq!(y(&s, a), 100.0, "the selected block stays");
        assert!(y(&s, b) > page_top(&s, 1) && y(&s, c) > page_top(&s, 1));
        assert!(
            s.sheets[0].canvas.selection.is_empty(),
            "the break is selected instead"
        );
    }

    #[test]
    fn writing_carries_on_at_the_top_of_the_new_page() {
        let (mut s, _) = three_blocks();
        s.sheets[0].canvas.insert_at = Pos2::new(100.0, 250.0);
        dispatch(&mut s, CommandId::DocSectionBreak);
        let margin = s.sheets[0].doc.page().margin();
        assert_eq!(
            s.sheets[0].canvas.insert_at,
            Pos2::new(margin, page_top(&s, 1) + margin)
        );
    }
}

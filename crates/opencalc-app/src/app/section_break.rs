//! Putting a section break at the insertion point.
//!
//! A break starts a new page. Everything below the insertion point on its page moves to
//! the top of the new page, the pages after it each move down one, and any breaks
//! after it move with them. Nothing above the insertion point is touched. This is pure
//! arithmetic on positions, so it is tested without a window.

use opencalc_core::document::{PageSetup, Point, Region, RegionId, Section};

use crate::canvas::adapt::{rect_of, Sizes};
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

/// Space left between the blocks that meet at a moved break, in grid steps.
const GAP_STEPS: f32 = 2.0;

/// What dragging the break that starts page `start` to document height `pointer_y`
/// moves. The break stays on its page; the blocks next to it change sides.
///
/// - The pointer is on the page above, higher than some of its blocks: those blocks go
///   onto the break's page, ahead of what is there, which moves down to make room.
/// - The pointer is on the break's page, lower than some of its blocks: those blocks go
///   up to the end of the page above, and the rest of the page closes up.
///
/// Distances between the blocks that move are kept, and so is their place on the grid.
/// A pointer on a farther page counts as the nearest edge of the two pages.
pub fn plan_move(
    setup: &PageSetup,
    regions: &[Region],
    sizes: &Sizes,
    start: usize,
    pointer_y: f32,
    step: f32,
) -> Vec<(RegionId, Point)> {
    if start == 0 || step <= 0.0 || step.is_nan() {
        return Vec::new();
    }
    let stride = setup.size().1 + GAP;
    let above = start - 1;
    // The top of a page's text area, where its grid starts.
    let top_of = |k: usize| k as f32 * stride + setup.margin();
    let gap = step * GAP_STEPS;
    let on_page = |k: usize| regions.iter().filter(move |r| page_of(setup, r.pos.y) == k);
    let bottom = |r: &Region| rect_of(r, sizes).max.y;
    let first_top = |list: &[&Region]| list.iter().map(|r| r.pos.y).fold(f32::INFINITY, f32::min);
    let pk = page_of(setup, pointer_y);
    if pk <= above {
        // Up: blocks of the page above, from the pointer down, go onto this page.
        let from = if pk < above {
            f32::NEG_INFINITY
        } else {
            pointer_y
        };
        let moving: Vec<&Region> = on_page(above).filter(|r| r.pos.y >= from).collect();
        if moving.is_empty() {
            return Vec::new();
        }
        let first = first_top(&moving);
        let last = moving
            .iter()
            .map(|r| bottom(r))
            .fold(f32::NEG_INFINITY, f32::max);
        let here: Vec<&Region> = on_page(start).collect();
        let target = if here.is_empty() {
            top_of(start)
        } else {
            first_top(&here)
        };
        // How far what is already here makes way: the moved span and a gap, in whole steps.
        let slot = ((last - first + gap) / step).ceil() * step;
        let lift = target - first;
        moving
            .iter()
            .map(|r| (r.id, Point::new(r.pos.x, r.pos.y + lift)))
            .chain(
                here.iter()
                    .map(|r| (r.id, Point::new(r.pos.x, r.pos.y + slot))),
            )
            .collect()
    } else {
        // Down: blocks of this page, down to the pointer, go up to the page above.
        let to = if pk > start { f32::INFINITY } else { pointer_y };
        let (moving, rest): (Vec<&Region>, Vec<&Region>) =
            on_page(start).partition(|r| r.pos.y < to);
        if moving.is_empty() {
            return Vec::new();
        }
        let first = first_top(&moving);
        let end_above = on_page(above).map(bottom).fold(f32::NEG_INFINITY, f32::max);
        let new_top = if end_above.is_finite() {
            top_of(above) + ((end_above + gap - top_of(above)) / step).ceil().max(0.0) * step
        } else {
            top_of(above)
        };
        let lift = new_top - first;
        // What stays closes up into the place the first moved block had.
        let close = if rest.is_empty() {
            0.0
        } else {
            first - first_top(&rest)
        };
        moving
            .iter()
            .map(|r| (r.id, Point::new(r.pos.x, r.pos.y + lift)))
            .chain(
                rest.iter()
                    .map(|r| (r.id, Point::new(r.pos.x, r.pos.y + close))),
            )
            .collect()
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

/// Dragging a break between blocks.
#[cfg(test)]
mod move_tests {
    use super::*;
    use opencalc_core::document::{RegionKind, Worksheet};
    use opencalc_core::edit::Edit;

    const STEP: f32 = 12.0;

    /// Blocks A, B and C on page one at 100, 200 and 300, and D at the top of page two.
    fn sheet() -> (Worksheet, [RegionId; 4]) {
        let mut doc = Worksheet::new("t");
        let stride = doc.page().size().1 + GAP;
        let top = stride + doc.page().margin();
        let ys = [100.0, 200.0, 300.0, top];
        let mut ids = [RegionId(0); 4];
        for (n, y) in ys.into_iter().enumerate() {
            let r = doc.new_region(RegionKind::math("a := 1"), Point::new(100.0, y));
            ids[n] = r.id;
            doc.apply(Edit::InsertRegions {
                regions: vec![(n, r)],
            })
            .unwrap();
        }
        (doc, ids)
    }

    fn run(doc: &Worksheet, pointer_y: f32) -> Vec<(RegionId, Point)> {
        plan_move(
            &doc.page(),
            doc.regions(),
            &Sizes::new(),
            1,
            pointer_y,
            STEP,
        )
    }

    fn y(moves: &[(RegionId, Point)], id: RegionId) -> Option<f32> {
        moves.iter().find(|(i, _)| *i == id).map(|(_, p)| p.y)
    }

    #[test]
    fn dragging_up_past_a_block_sends_it_to_the_next_page_ahead_of_what_is_there() {
        let (doc, [a, b, c, d]) = sheet();
        // The pointer is between B and C, on page one.
        let m = run(&doc, 250.0);
        assert_eq!(y(&m, a), None);
        assert_eq!(y(&m, b), None);
        let top = doc.regions()[3].pos.y;
        assert_eq!(y(&m, c), Some(top), "C takes the top of page two");
        assert!(y(&m, d).unwrap() > top + 20.0, "D makes way for it");
        // D moved by whole grid steps, so it is still on the lattice.
        let shift = y(&m, d).unwrap() - top;
        assert!(
            (shift / STEP - (shift / STEP).round()).abs() < 1e-3,
            "{shift}"
        );
    }

    #[test]
    fn dragging_further_up_sends_more_blocks_and_keeps_their_distances() {
        let (doc, [_, b, c, _]) = sheet();
        let m = run(&doc, 150.0);
        assert!((y(&m, c).unwrap() - y(&m, b).unwrap() - 100.0).abs() < 0.001);
    }

    #[test]
    fn dragging_down_into_page_two_pulls_the_blocks_above_the_pointer_up_to_page_one() {
        let (doc, [_, _, c, d]) = sheet();
        let below_d = doc.regions()[3].pos.y + 5.0;
        let m = run(&doc, below_d);
        let new_d = y(&m, d).unwrap();
        assert!(
            new_d > 300.0 && new_d < 600.0,
            "D follows C on page one: {new_d}"
        );
        assert_eq!(y(&m, c), None, "page one's own blocks stay put");
    }

    #[test]
    fn the_rest_of_the_page_closes_up_after_a_block_leaves_it() {
        let (mut doc, [_, _, _, d]) = sheet();
        let stride = doc.page().size().1 + GAP;
        let second = doc.new_region(
            RegionKind::math("b := 2"),
            Point::new(100.0, stride + 200.0),
        );
        let e = second.id;
        doc.apply(Edit::InsertRegions {
            regions: vec![(4, second)],
        })
        .unwrap();
        let d_top = doc.region(d).unwrap().pos.y;
        let m = run(&doc, d_top + 40.0);
        assert_eq!(y(&m, e), Some(d_top), "E takes the place D had");
    }

    #[test]
    fn a_pointer_in_the_gap_or_above_the_first_block_moves_nothing() {
        let (doc, _) = sheet();
        let (_, h) = doc.page().size();
        assert!(
            run(&doc, h + 5.0).is_empty(),
            "the gap is the page above's end"
        );
        let top = doc.regions()[3].pos.y;
        assert!(
            run(&doc, top - 0.5).is_empty(),
            "nothing above the pointer to pull up"
        );
    }

    #[test]
    fn a_pointer_on_a_far_page_counts_as_the_nearest_edge() {
        let (doc, [a, b, c, _]) = sheet();
        let m = run(&doc, -500.0);
        assert!(
            y(&m, a).is_some() && y(&m, b).is_some() && y(&m, c).is_some(),
            "all of page one goes"
        );
    }

    #[test]
    fn a_break_on_the_first_page_cannot_be_moved() {
        let (doc, _) = sheet();
        let m = plan_move(&doc.page(), doc.regions(), &Sizes::new(), 0, 100.0, STEP);
        assert!(m.is_empty());
    }
}

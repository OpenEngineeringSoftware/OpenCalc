//! Section breaks: putting one at the insertion point, and moving one by dragging it.
//!
//! A break starts a new page, and remembers where it is on the page above (its blue
//! line is drawn there). The blocks below the line are on the new page. Putting a break
//! in moves everything below the insertion point onto a fresh page; dragging the line
//! moves the blocks it passes from one side to the other. This is pure arithmetic on
//! positions, so it is tested without a window.

use opencalc_core::document::{PageSetup, Point, Region, RegionId, Section};

use crate::canvas::adapt::{rect_of, Sizes};
use crate::canvas::page::{break_y, text_height, text_top, GAP, MIN_AT};

/// A block as the planning sees it: where it is and how tall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub id: RegionId,
    pub x: f32,
    pub y: f32,
    pub h: f32,
}

impl Block {
    fn bottom(&self) -> f32 {
        self.y + self.h
    }

    fn at(&self, y: f32) -> (RegionId, Point) {
        (self.id, Point::new(self.x, y))
    }
}

/// Every region as a block.
pub fn blocks(regions: &[Region], sizes: &Sizes) -> Vec<Block> {
    regions
        .iter()
        .map(|r| Block {
            id: r.id,
            x: r.pos.x,
            y: r.pos.y,
            h: rect_of(r, sizes).height(),
        })
        .collect()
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

/// How far under a block a break's line rests when it is put in beside that block.
const LINE_CLEARANCE: f32 = 4.0;

/// What putting in a break changes.
#[derive(Debug, PartialEq)]
pub struct Plan {
    /// The page the new section starts on (from 0).
    pub start: usize,
    /// Blocks that move, and where to.
    pub moves: Vec<(RegionId, Point)>,
    /// The section list afterwards: the new break, and the later ones moved on a page.
    pub sections: Vec<Section>,
}

/// The plan for a break at document height `cursor_y`: everything below it on its page
/// goes to the top of a new page, the pages after it each move down one, and any breaks
/// after it move with them. Nothing above it is touched.
pub fn plan(setup: &PageSetup, blocks: &[Block], sections: &[Section], cursor_y: f32) -> Plan {
    let stride = setup.size().1 + GAP;
    let k = page_of(setup, cursor_y);
    let start = k + 1;
    // The first block below the cursor lands on the new page's top margin, so what
    // follows the break starts where a page starts. Moving the rest by the same amount
    // keeps every distance, and so their place on the grid.
    let below = |b: &&Block| b.y >= cursor_y && page_of(setup, b.y) == k;
    let first = blocks
        .iter()
        .filter(below)
        .map(|b| b.y)
        .fold(f32::INFINITY, f32::min);
    let lift = if first.is_finite() {
        text_top(setup, start) - first
    } else {
        0.0
    };
    let moves = blocks
        .iter()
        .filter_map(|b| {
            let dy = if below(&b) {
                lift
            } else if page_of(setup, b.y) > k {
                stride
            } else {
                return None;
            };
            Some(b.at(b.y + dy))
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
    // The line goes where the cursor is, but not through a block: if the cursor is inside
    // the height of a block above it, the line rests just under that block, and never
    // below the first block that moves.
    let above_bottom = blocks
        .iter()
        .filter(|b| b.y < cursor_y && page_of(setup, b.y) == k)
        .map(Block::bottom)
        .fold(f32::NEG_INFINITY, f32::max);
    let mut line = cursor_y;
    if above_bottom.is_finite() && line < above_bottom + LINE_CLEARANCE {
        line = above_bottom + LINE_CLEARANCE;
    }
    if first.is_finite() {
        line = line.min(first);
    }
    let mut new = Section::new("", start);
    new.at =
        Some((line - text_top(setup, k)).clamp(MIN_AT.min(text_height(setup)), text_height(setup)));
    list.push(new);
    Plan {
        start,
        moves,
        sections: opencalc_core::document::sanitised_sections(&list),
    }
}

/// Space left between the blocks that meet at a moved break, in grid steps.
const GAP_STEPS: f32 = 2.0;

/// Where a dragged break ends up.
#[derive(Debug, PartialEq)]
pub struct MovePlan {
    /// The break's new place on the page above (see `Section::at`).
    pub at: f32,
    /// Every block on the two pages next to the break, with where it goes. Blocks that
    /// do not move are listed too, so one undo puts everything back.
    pub moves: Vec<(RegionId, Point)>,
}

/// Where dragging `section`'s break so that its line is at document height `line_y`
/// leaves the blocks. `blocks` are as they were when the drag began, so a drag can go
/// back and forth.
///
/// - The line on the page above, higher than some of that page's blocks: those blocks go
///   onto the break's page, ahead of what is there, which moves down to make room.
/// - The line lower on that page: nothing changes sides. The line moves where it is put.
/// - The line pulled down onto the break's page: the blocks it passes go up to the page
///   above, below the line's old place, and the line follows them.
///
/// Distances between the blocks that move are kept, and so is their place on the grid.
/// A line put on a farther page counts as the nearest edge of the two pages.
pub fn plan_move(
    setup: &PageSetup,
    blocks: &[Block],
    section: &Section,
    line_y: f32,
    step: f32,
) -> MovePlan {
    let start = section.start_page;
    let above = start.saturating_sub(1);
    let line0 = break_y(setup, section);
    let near = |b: &&Block| {
        let p = page_of(setup, b.y);
        p == above || p == start
    };
    let keep = MovePlan {
        at: line0 - text_top(setup, above),
        moves: blocks.iter().filter(near).map(|b| b.at(b.y)).collect(),
    };
    if start == 0 || step <= 0.0 || step.is_nan() || line_y.is_nan() {
        return keep;
    }
    let top = text_top(setup, above);
    let gap = step * GAP_STEPS;
    let on_page = |k: usize| blocks.iter().filter(move |b| page_of(setup, b.y) == k);
    let first_top = |list: &[&Block]| list.iter().map(|b| b.y).fold(f32::INFINITY, f32::min);
    if page_of(setup, line_y) <= above {
        let least = top + MIN_AT.min(text_height(setup));
        let y = if page_of(setup, line_y) < above {
            least
        } else {
            line_y.clamp(least, top + text_height(setup))
        };
        // Whatever the line touches goes below it: only blocks wholly above it stay.
        let moving: Vec<&Block> = on_page(above).filter(|b| b.bottom() > y).collect();
        let here: Vec<&Block> = on_page(start).collect();
        let mut moves: Vec<(RegionId, Point)> = on_page(above)
            .filter(|b| b.bottom() <= y)
            .map(|b| b.at(b.y))
            .collect();
        if moving.is_empty() {
            let floor = on_page(above).map(Block::bottom).fold(top, f32::max);
            let (pulled, stay) = pull_up(setup, &here, (floor, y, gap, step), start);
            moves.extend(pulled);
            moves.extend(stay);
        } else {
            let first = first_top(&moving);
            let last = moving
                .iter()
                .map(|b| b.bottom())
                .fold(f32::NEG_INFINITY, f32::max);
            let target = if here.is_empty() {
                text_top(setup, start)
            } else {
                first_top(&here)
            };
            // How far what is already here makes way: the moved span and a gap, in whole steps.
            let slot = ((last - first + gap) / step).ceil() * step;
            moves.extend(moving.iter().map(|b| b.at(b.y + target - first)));
            moves.extend(here.iter().map(|b| b.at(b.y + slot)));
        }
        return MovePlan { at: y - top, moves };
    }
    // Down: blocks of this page, down to the line, go up to the page above.
    let to = if page_of(setup, line_y) > start {
        f32::INFINITY
    } else {
        line_y
    };
    let (moving, rest): (Vec<&Block>, Vec<&Block>) = on_page(start).partition(|b| b.y < to);
    if moving.is_empty() {
        return keep;
    }
    let first = first_top(&moving);
    // They continue the page above from where the line was, a couple of steps under it,
    // on the grid.
    let new_top = top + ((line0 + gap - top) / step).ceil().max(0.0) * step;
    let lift = new_top - first;
    let bottom = moving
        .iter()
        .map(|b| b.bottom() + lift)
        .fold(f32::NEG_INFINITY, f32::max);
    let mut moves: Vec<(RegionId, Point)> = on_page(above).map(|b| b.at(b.y)).collect();
    moves.extend(moving.iter().map(|b| b.at(b.y + lift)));
    moves.extend(rest.iter().map(|b| b.at(b.y)));
    MovePlan {
        at: (bottom + gap / 2.0 - top).clamp(0.0, text_height(setup)),
        moves,
    }
}

/// Blocks and where they go.
type Moves = Vec<(RegionId, Point)>;

/// The line is below everything on the page above: blocks from the top of the next page
/// come back up under that content when the line is dragged down past where their feet
/// would be, in order, keeping their distances. What is left on the next page moves up
/// to its top margin, so no hole is left there. `floor` is where the content above ends.
/// Returns the new places of the blocks pulled and of those left.
fn pull_up(
    setup: &PageSetup,
    here: &[&Block],
    (floor, line, gap, step): (f32, f32, f32, f32),
    start: usize,
) -> (Moves, Moves) {
    let mut sorted: Vec<&Block> = here.to_vec();
    sorted.sort_by(|a, b| a.y.total_cmp(&b.y));
    let Some(first) = sorted.first() else {
        return (Vec::new(), Vec::new());
    };
    let new_top = ((floor + gap) / step).ceil() * step;
    let lift = new_top - first.y;
    let n = sorted
        .iter()
        .take_while(|b| b.bottom() + lift <= line)
        .count();
    if n == 0 {
        return (Vec::new(), here.iter().map(|b| b.at(b.y)).collect());
    }
    let pulled = sorted[..n].iter().map(|b| b.at(b.y + lift)).collect();
    let rest = &sorted[n..];
    let up = rest.first().map_or(0.0, |r| r.y - text_top(setup, start));
    let left = rest.iter().map(|b| b.at(b.y - up)).collect();
    (pulled, left)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 12.0;

    fn setup() -> PageSetup {
        PageSetup::default()
    }

    fn block(n: u64, y: f32) -> Block {
        Block {
            id: RegionId(n),
            x: 100.0,
            y,
            h: 30.0,
        }
    }

    fn stride() -> f32 {
        setup().size().1 + GAP
    }

    fn y(moves: &[(RegionId, Point)], n: u64) -> Option<f32> {
        moves
            .iter()
            .find(|(i, _)| *i == RegionId(n))
            .map(|(_, p)| p.y)
    }

    // ---- putting a break in

    #[test]
    fn the_content_below_the_cursor_goes_to_the_top_of_the_new_page_and_the_rest_stays() {
        let b = [block(1, 100.0), block(2, 200.0), block(3, 300.0)];
        let p = plan(&setup(), &b, &[], 250.0);
        assert_eq!(p.start, 1);
        assert_eq!(y(&p.moves, 1), None, "above the cursor: untouched");
        assert_eq!(y(&p.moves, 2), None);
        assert_eq!(y(&p.moves, 3), Some(text_top(&setup(), 1)));
    }

    #[test]
    fn the_break_remembers_where_it_is_on_its_page() {
        let p = plan(&setup(), &[block(1, 100.0)], &[], 250.0);
        let at = p.sections[0].at.unwrap();
        assert!((at - (250.0 - text_top(&setup(), 0))).abs() < 0.001, "{at}");
    }

    #[test]
    fn the_line_does_not_go_through_a_block() {
        // The cursor is inside the height of block 1 (100 to 130); block 2 is below.
        let b = [block(1, 100.0), block(2, 200.0)];
        let p = plan(&setup(), &b, &[], 120.0);
        let line = p.sections[0].at.unwrap() + text_top(&setup(), 0);
        assert!(
            (130.0..=200.0).contains(&line),
            "just under block 1: {line}"
        );
        assert_eq!(y(&p.moves, 1), None, "block 1 stays above it");
        assert!(y(&p.moves, 2).is_some(), "block 2 goes below it");
    }

    #[test]
    fn a_cursor_in_the_clear_gap_between_blocks_is_used_as_it_is() {
        let b = [block(1, 100.0), block(2, 300.0)];
        let p = plan(&setup(), &b, &[], 220.0);
        let line = p.sections[0].at.unwrap() + text_top(&setup(), 0);
        assert!((line - 220.0).abs() < 0.001, "{line}");
    }

    #[test]
    fn distances_between_the_moved_blocks_are_kept() {
        let b = [block(1, 100.0), block(2, 300.0), block(3, 360.0)];
        let p = plan(&setup(), &b, &[], 200.0);
        let (a, c) = (y(&p.moves, 2).unwrap(), y(&p.moves, 3).unwrap());
        assert!((c - a - 60.0).abs() < 0.001);
    }

    #[test]
    fn later_pages_move_down_exactly_one_page() {
        let later = stride() + 150.0;
        let b = [block(1, 100.0), block(2, 400.0), block(3, later)];
        let p = plan(&setup(), &b, &[], 250.0);
        assert_eq!(y(&p.moves, 3), Some(later + stride()));
    }

    #[test]
    fn a_break_at_the_end_of_the_content_just_adds_the_page() {
        let p = plan(&setup(), &[block(1, 100.0), block(2, 200.0)], &[], 900.0);
        assert!(p.moves.is_empty());
        assert_eq!(p.sections.len(), 1);
        assert_eq!(p.sections[0].start_page, 1);
    }

    #[test]
    fn breaks_after_the_cursor_move_on_with_their_content_and_earlier_ones_stay() {
        let existing = [Section::new("Early", 1), Section::new("Late", 3)];
        let p = plan(&setup(), &[block(1, 100.0)], &existing, stride() + 100.0);
        let starts: Vec<(&str, usize)> = p
            .sections
            .iter()
            .map(|s| (s.name.as_str(), s.start_page))
            .collect();
        assert_eq!(starts, [("Early", 1), ("", 2), ("Late", 4)]);
    }

    #[test]
    fn a_break_on_a_later_page_starts_the_page_after_it() {
        let p = plan(&setup(), &[block(1, 100.0)], &[], 2.0 * stride() + 50.0);
        assert_eq!(p.start, 3);
    }

    #[test]
    fn the_gap_belongs_to_the_page_above() {
        let (_, h) = setup().size();
        assert_eq!(page_of(&setup(), h + 5.0), 0);
        assert_eq!(page_of(&setup(), h + GAP + 1.0), 1);
        assert_eq!(page_of(&setup(), -10.0), 0);
        assert_eq!(page_of(&setup(), f32::NAN), 0);
    }

    // ---- dragging one

    /// Blocks 1, 2 and 3 on page one at 100, 200 and 300, block 4 at the top of page
    /// two, and a break at 360 on page one.
    fn dragged() -> ([Block; 4], Section) {
        let top2 = text_top(&setup(), 1);
        let mut s = Section::new("", 1);
        s.at = Some(360.0 - text_top(&setup(), 0));
        (
            [
                block(1, 100.0),
                block(2, 200.0),
                block(3, 300.0),
                block(4, top2),
            ],
            s,
        )
    }

    #[test]
    fn dragging_up_past_a_block_sends_it_to_the_next_page_ahead_of_what_is_there() {
        let (b, s) = dragged();
        let p = plan_move(&setup(), &b, &s, 250.0, STEP);
        assert_eq!(y(&p.moves, 1), Some(100.0));
        assert_eq!(y(&p.moves, 2), Some(200.0), "above the line: untouched");
        let top2 = text_top(&setup(), 1);
        assert_eq!(
            y(&p.moves, 3),
            Some(top2),
            "block 3 takes the top of page two"
        );
        let shift = y(&p.moves, 4).unwrap() - top2;
        assert!(shift > 30.0, "block 4 makes way");
        assert!(
            (shift / STEP - (shift / STEP).round()).abs() < 1e-3,
            "on the grid: {shift}"
        );
    }

    #[test]
    fn a_block_the_line_cuts_through_goes_below_it() {
        let (b, s) = dragged();
        // Block 2 is at 200 and 30 high: a line at 215 cuts it.
        let p = plan_move(&setup(), &b, &s, 215.0, STEP);
        assert_eq!(y(&p.moves, 1), Some(100.0));
        assert!(
            y(&p.moves, 2).unwrap() >= text_top(&setup(), 1),
            "sent over"
        );
        let q = plan_move(&setup(), &b, &s, 231.0, STEP);
        assert_eq!(y(&q.moves, 2), Some(200.0), "wholly above: stays");
    }

    #[test]
    fn the_line_goes_exactly_where_it_is_put() {
        let (b, s) = dragged();
        let p = plan_move(&setup(), &b, &s, 250.0, STEP);
        assert!(
            (p.at - (250.0 - text_top(&setup(), 0))).abs() < 0.001,
            "{}",
            p.at
        );
        // And in blank space just below the last block, where nothing changes sides.
        let q = plan_move(&setup(), &b, &s, 340.0, STEP);
        assert!((q.at - (340.0 - text_top(&setup(), 0))).abs() < 0.001);
        assert_eq!(y(&q.moves, 3), Some(300.0), "nothing moved");
        assert_eq!(y(&q.moves, 4), Some(text_top(&setup(), 1)));
    }

    #[test]
    fn dragging_further_up_sends_more_blocks_and_keeps_their_distances() {
        let (b, s) = dragged();
        let p = plan_move(&setup(), &b, &s, 150.0, STEP);
        assert!((y(&p.moves, 3).unwrap() - y(&p.moves, 2).unwrap() - 100.0).abs() < 0.001);
    }

    #[test]
    fn a_drag_can_go_back_where_it_came_from() {
        let (b, s) = dragged();
        // Up past two blocks, then back down: planned from the start each time.
        let _ = plan_move(&setup(), &b, &s, 150.0, STEP);
        let back = plan_move(&setup(), &b, &s, 360.0, STEP);
        assert_eq!(y(&back.moves, 3), Some(300.0));
        assert_eq!(y(&back.moves, 4), Some(text_top(&setup(), 1)));
    }

    #[test]
    fn dragging_the_line_down_on_its_own_page_brings_back_what_was_sent_over() {
        let (b, s) = dragged();
        let top2 = text_top(&setup(), 1);
        // Far enough down for block 4 (30 high) to fit under block 3.
        let p = plan_move(&setup(), &b, &s, 600.0, STEP);
        let new = y(&p.moves, 4).unwrap();
        assert!(new > 330.0 && new < top2, "back on page one: {new}");
        assert!(
            (p.at - (600.0 - text_top(&setup(), 0))).abs() < 0.001,
            "line stays"
        );
        assert_eq!(y(&p.moves, 3), Some(300.0));
    }

    #[test]
    fn what_is_left_on_page_two_moves_up_to_its_top() {
        let (v, s) = dragged();
        let top2 = text_top(&setup(), 1);
        let all: Vec<Block> = v.iter().copied().chain([block(5, top2 + 200.0)]).collect();
        let p = plan_move(&setup(), &all, &s, 450.0, STEP);
        assert!(y(&p.moves, 4).unwrap() < top2, "pulled up");
        assert_eq!(y(&p.moves, 5), Some(top2), "the next one starts the page");
    }

    #[test]
    fn pulling_the_line_down_into_page_two_brings_the_block_it_passes_up() {
        let (b, s) = dragged();
        let below = text_top(&setup(), 1) + 5.0;
        let p = plan_move(&setup(), &b, &s, below, STEP);
        let new = y(&p.moves, 4).unwrap();
        // Block 4 follows the line's old place on page one, a couple of steps below it.
        assert!(new > 360.0 && new < 360.0 + 4.0 * STEP, "{new}");
        assert_eq!(
            y(&p.moves, 3),
            Some(300.0),
            "page one's own blocks stay put"
        );
        // The line follows the block it pulled up.
        let at = p.at + text_top(&setup(), 0);
        assert!(at > new + 30.0 - 1.0, "under the block: {at} against {new}");
    }

    #[test]
    fn the_rest_of_page_two_is_left_where_it_is_when_a_block_is_pulled_up() {
        let (v, s) = dragged();
        let top2 = text_top(&setup(), 1);
        let all: Vec<Block> = v.iter().copied().chain([block(5, top2 + 200.0)]).collect();
        let p = plan_move(&setup(), &all, &s, top2 + 40.0, STEP);
        assert_eq!(
            y(&p.moves, 5),
            Some(top2 + 200.0),
            "no jump for the block below"
        );
    }

    #[test]
    fn a_line_in_the_gap_goes_to_the_foot_and_takes_what_fits_under_the_blocks() {
        let (b, s) = dragged();
        let (_, h) = setup().size();
        let p = plan_move(&setup(), &b, &s, h + 5.0, STEP);
        assert_eq!(y(&p.moves, 3), Some(300.0));
        let foot = text_height(&setup());
        assert!((p.at - foot).abs() < 0.001, "at the foot: {}", p.at);
        assert!(
            y(&p.moves, 4).unwrap() < text_top(&setup(), 1),
            "came back up"
        );
    }

    #[test]
    fn a_line_on_a_far_page_counts_as_the_nearest_edge() {
        let (b, s) = dragged();
        let p = plan_move(&setup(), &b, &s, -500.0, STEP);
        assert_eq!(p.at, MIN_AT, "one line down from the top of the page");
        assert!(
            y(&p.moves, 1).unwrap() > text_top(&setup(), 1) - 1.0,
            "all of page one goes"
        );
    }

    #[test]
    fn a_break_on_the_first_page_cannot_be_moved() {
        let (b, _) = dragged();
        let first = Section::new("", 0);
        let p = plan_move(&setup(), &b, &first, 100.0, STEP);
        assert_eq!(y(&p.moves, 1), Some(100.0));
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
        let at = s.sheets[0].doc.sections()[0]
            .at
            .expect("it knows where it is");
        assert!((at + margin - 250.0).abs() < 0.01, "at the cursor: {at}");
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

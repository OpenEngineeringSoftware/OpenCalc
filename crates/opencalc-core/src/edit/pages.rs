//! Adding, moving and removing pages. Each is one [`Edit`], so it is one undo step: the
//! blocks on the pages that change place move with them, and the page count follows.
//!
//! The caller says how many pages are showing (`total`): the worksheet keeps only a least
//! count, and content reaching further down makes more pages than that.

use super::{Edit, EditError};
use crate::document::{page_of, MasterId, Point, RegionId, Worksheet, MAX_PAGES, PAGE_GAP};

impl Worksheet {
    /// The edit that puts a blank page at position `at` (from 0; `total` puts it last):
    /// everything on that page and the ones after it moves down one page.
    pub fn insert_page_edit(&self, at: usize, total: usize) -> Result<Edit, EditError> {
        if at > total {
            return Err(EditError::NoSuchPage(at));
        }
        if total >= MAX_PAGES {
            return Err(EditError::TooManyPages);
        }
        let moves = self.page_moves(total, |p| if p >= at { p + 1 } else { p });
        // The new page uses the master of the page before it.
        let before = at
            .checked_sub(1)
            .and_then(|p| self.page_masters.get(p).copied().flatten());
        let masters = self.masters_after(
            total,
            total + 1,
            |p| Some(if p >= at { p + 1 } else { p }),
            |q| if q == at { before } else { None },
        );
        Ok(batch(None, moves, total + 1, masters))
    }

    /// The edit that takes page `at` away with everything on it. The pages after it move
    /// up. Fails if a block on it is locked, and for the only page.
    pub fn remove_page_edit(&self, at: usize, total: usize) -> Result<Edit, EditError> {
        if at >= total {
            return Err(EditError::NoSuchPage(at));
        }
        if total <= 1 {
            return Err(EditError::LastPage);
        }
        let setup = self.page;
        let on_it: Vec<RegionId> = self
            .regions
            .iter()
            .filter(|r| page_of(&setup, r.pos.y, total) == at)
            .map(|r| r.id)
            .collect();
        if let Some(locked) = self
            .regions
            .iter()
            .find(|r| r.locked && on_it.contains(&r.id))
        {
            return Err(EditError::Locked(locked.id));
        }
        // The blocks on the removed page are deleted, not moved.
        let moves = self
            .page_moves(total, |p| if p > at { p - 1 } else { p })
            .into_iter()
            .filter(|(id, _)| !on_it.contains(id))
            .collect();
        let delete = (!on_it.is_empty()).then_some(Edit::DeleteRegions { ids: on_it });
        let masters = self.masters_after(
            total,
            total - 1,
            |p| match p.cmp(&at) {
                std::cmp::Ordering::Less => Some(p),
                std::cmp::Ordering::Equal => None,
                std::cmp::Ordering::Greater => Some(p - 1),
            },
            |_| None,
        );
        Ok(batch(delete, moves, total - 1, masters))
    }

    /// The edit that moves page `from` to position `to`, with what is on it. The pages
    /// between them shift by one.
    pub fn move_page_edit(&self, from: usize, to: usize, total: usize) -> Result<Edit, EditError> {
        for p in [from, to] {
            if p >= total {
                return Err(EditError::NoSuchPage(p));
            }
        }
        let place = |p: usize| {
            if p == from {
                to
            } else if from < to && p > from && p <= to {
                p - 1
            } else if to < from && p >= to && p < from {
                p + 1
            } else {
                p
            }
        };
        let masters = self.masters_after(total, total, |p| Some(place(p)), |_| None);
        Ok(batch(None, self.page_moves(total, place), total, masters))
    }

    /// New positions for the blocks whose page changes under `place`. Each keeps its
    /// distance from its page's top.
    fn page_moves(&self, total: usize, place: impl Fn(usize) -> usize) -> Vec<(RegionId, Point)> {
        let setup = self.page;
        let stride = setup.size().1 + PAGE_GAP;
        self.regions
            .iter()
            .filter_map(|r| {
                let from = page_of(&setup, r.pos.y, total);
                let to = place(from);
                (to != from).then(|| {
                    let dy = (to as f32 - from as f32) * stride;
                    (r.id, Point::new(r.pos.x, r.pos.y + dy))
                })
            })
            .collect()
    }
}

fn batch(
    delete: Option<Edit>,
    moves: Vec<(RegionId, Point)>,
    pages: usize,
    masters: Vec<Option<MasterId>>,
) -> Edit {
    let mut edits: Vec<Edit> = delete.into_iter().collect();
    if !moves.is_empty() {
        edits.push(Edit::ShiftRegions { moves });
    }
    edits.push(Edit::SetPages(pages));
    edits.push(Edit::SetPageMasters(masters));
    Edit::Batch(edits)
}

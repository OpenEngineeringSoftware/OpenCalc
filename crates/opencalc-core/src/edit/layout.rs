//! Edits that lay out the pages: moving blocks, and moving a section break with the
//! blocks that change sides.

use super::{Edit, EditError};
use crate::document::{Point, RegionId, Worksheet};

impl Worksheet {
    pub(super) fn set_break(
        &mut self,
        index: usize,
        at: Option<f32>,
        moves: &[(RegionId, Point)],
    ) -> Result<Edit, EditError> {
        if index >= self.sections.len() {
            return Err(EditError::NoSuchSection(index));
        }
        let undo = self.move_regions(moves, false)?;
        let was = std::mem::replace(&mut self.sections[index].at, crate::document::clean_at(at));
        Ok(Edit::SetBreak {
            index,
            at: was,
            moves: undo,
        })
    }

    /// Move the regions; with `respect_locks`, a locked one stops the whole move. The
    /// result is what puts them back.
    pub(super) fn move_regions(
        &mut self,
        moves: &[(RegionId, Point)],
        respect_locks: bool,
    ) -> Result<Vec<(RegionId, Point)>, EditError> {
        for (k, (id, _)) in moves.iter().enumerate() {
            if moves[..k].iter().any(|(other, _)| other == id) {
                return Err(EditError::Duplicate(*id));
            }
            if self.region(*id).is_none() {
                return Err(EditError::NoSuchRegion(*id));
            }
            if respect_locks {
                self.unlocked(*id)?;
            }
        }
        let mut undo = Vec::with_capacity(moves.len());
        for (id, to) in moves {
            let region = self.region_mut(*id)?;
            undo.push((*id, std::mem::replace(&mut region.pos, *to)));
        }
        Ok(undo)
    }
}

//! Edits to page masters and to which page uses which.

use super::{Edit, EditError};
use crate::document::{
    clean_master_name, Master, MasterId, Region, RegionId, Worksheet, MAX_MASTERS,
};

impl Worksheet {
    /// Replace the masters. Everything is checked first: at most [`MAX_MASTERS`], each
    /// with its own number, blocks only of kinds a master may hold, and block numbers that
    /// are not used twice (here or on the pages). A page that used a master that is gone
    /// uses none.
    pub(super) fn set_masters(&mut self, masters: &[Master]) -> Result<Edit, EditError> {
        if masters.len() > MAX_MASTERS {
            return Err(EditError::TooManyMasters);
        }
        let mut ids: Vec<MasterId> = Vec::new();
        let mut blocks: Vec<RegionId> = self.regions.iter().map(|r| r.id).collect();
        for m in masters {
            if ids.contains(&m.id) {
                return Err(EditError::DuplicateMaster(m.id));
            }
            ids.push(m.id);
            for r in &m.regions {
                if !Master::allows(&r.kind) {
                    return Err(EditError::NotForAMaster(r.id));
                }
                if blocks.contains(&r.id) {
                    return Err(EditError::Duplicate(r.id));
                }
                blocks.push(r.id);
            }
        }
        let mut next: Vec<Master> = masters.to_vec();
        for m in &mut next {
            m.name = clean_master_name(&m.name);
        }
        let old = std::mem::replace(&mut self.masters, next);
        // The inverse must restore the pages' choices too, so a removed master that pages
        // used comes back in use.
        let kept: Vec<Option<MasterId>> = self
            .page_masters
            .iter()
            .map(|p| p.filter(|id| ids.contains(id)))
            .collect();
        let before = std::mem::replace(&mut self.page_masters, trimmed(kept));
        Ok(Edit::Batch(vec![
            Edit::SetMasters(old),
            Edit::SetPageMasters(before),
        ]))
    }

    pub(super) fn set_page_masters(
        &mut self,
        assigned: &[Option<MasterId>],
    ) -> Result<Edit, EditError> {
        if let Some(missing) = assigned
            .iter()
            .flatten()
            .find(|id| self.master(**id).is_none())
        {
            return Err(EditError::NoSuchMaster(*missing));
        }
        let old = std::mem::replace(&mut self.page_masters, trimmed(assigned.to_vec()));
        Ok(Edit::SetPageMasters(old))
    }

    /// The edit that adds an empty master called `name`, and the new master's number. It
    /// is not assigned to any page.
    pub fn add_master_edit(&self, name: &str) -> Result<(Edit, MasterId), EditError> {
        if self.masters.len() >= MAX_MASTERS {
            return Err(EditError::TooManyMasters);
        }
        let id = MasterId(self.masters.iter().map(|m| m.id.0 + 1).max().unwrap_or(1));
        let mut all = self.masters.clone();
        all.push(Master::new(id, name));
        Ok((Edit::SetMasters(all), id))
    }

    /// The edit that renames master `id`.
    pub fn rename_master_edit(&self, id: MasterId, name: &str) -> Result<Edit, EditError> {
        let mut all = self.masters.clone();
        all.iter_mut()
            .find(|m| m.id == id)
            .ok_or(EditError::NoSuchMaster(id))?
            .name = name.to_owned();
        Ok(Edit::SetMasters(all))
    }

    /// The edit that removes master `id` with its blocks. Pages that used it use none.
    pub fn remove_master_edit(&self, id: MasterId) -> Result<Edit, EditError> {
        if self.master(id).is_none() {
            return Err(EditError::NoSuchMaster(id));
        }
        let all: Vec<Master> = self
            .masters
            .iter()
            .filter(|m| m.id != id)
            .cloned()
            .collect();
        Ok(Edit::SetMasters(all))
    }

    /// The edit that puts `regions` on the end of master `id`.
    pub fn add_to_master_edit(
        &self,
        id: MasterId,
        regions: Vec<Region>,
    ) -> Result<Edit, EditError> {
        let mut all = self.masters.clone();
        all.iter_mut()
            .find(|m| m.id == id)
            .ok_or(EditError::NoSuchMaster(id))?
            .regions
            .extend(regions);
        Ok(Edit::SetMasters(all))
    }

    /// The edit that takes the blocks `ids` off master `id`.
    pub fn remove_from_master_edit(
        &self,
        id: MasterId,
        ids: &[RegionId],
    ) -> Result<Edit, EditError> {
        let mut all = self.masters.clone();
        let master = all
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or(EditError::NoSuchMaster(id))?;
        if let Some(locked) = master
            .regions
            .iter()
            .find(|r| r.locked && ids.contains(&r.id))
        {
            return Err(EditError::Locked(locked.id));
        }
        master.regions.retain(|r| !ids.contains(&r.id));
        Ok(Edit::SetMasters(all))
    }

    /// The edit that makes page `page` use master `master` (none: no master).
    pub fn assign_master_edit(
        &self,
        page: usize,
        master: Option<MasterId>,
    ) -> Result<Edit, EditError> {
        if let Some(id) = master.filter(|id| self.master(*id).is_none()) {
            return Err(EditError::NoSuchMaster(id));
        }
        let mut all = self.page_masters.clone();
        if all.len() <= page {
            all.resize(page + 1, None);
        }
        all[page] = master;
        Ok(Edit::SetPageMasters(all))
    }

    /// The choices after pages change places. `place` says where old page `p` goes
    /// (`None`: it is gone); a page that no old page goes to takes `fill` (a page just
    /// added uses the master of the page before it).
    pub(super) fn masters_after(
        &self,
        total: usize,
        new_total: usize,
        place: impl Fn(usize) -> Option<usize>,
        fill: impl Fn(usize) -> Option<MasterId>,
    ) -> Vec<Option<MasterId>> {
        let old = |p: usize| self.page_masters.get(p).copied().flatten();
        let mut next: Vec<Option<MasterId>> = vec![None; new_total];
        let mut covered = vec![false; new_total];
        for p in 0..total {
            if let Some(q) = place(p).filter(|q| *q < new_total) {
                next[q] = old(p);
                covered[q] = true;
            }
        }
        for (q, slot) in next.iter_mut().enumerate() {
            if !covered[q] {
                *slot = fill(q);
            }
        }
        trimmed(next)
    }
}

/// Without the pages at the end that use no master: they are the same as none.
fn trimmed(mut list: Vec<Option<MasterId>>) -> Vec<Option<MasterId>> {
    while list.last().is_some_and(Option::is_none) {
        list.pop();
    }
    list
}

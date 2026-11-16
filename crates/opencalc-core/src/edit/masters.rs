//! Edits to page masters and to which page uses which.

use super::{Edit, EditError};
use crate::document::{
    clean_master_name, normalise_choices, Master, MasterId, Point, Property, Region, RegionId,
    RegionKind, Run, RunStyle, Worksheet, MAX_MASTERS,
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
        let before = std::mem::replace(&mut self.page_masters, normalise_choices(kept));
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
        let old = std::mem::replace(&mut self.page_masters, normalise_choices(assigned.to_vec()));
        Ok(Edit::SetPageMasters(old))
    }

    /// Replace the document data. Names must be usable in a field, unique, and not the page
    /// number or the title; values are cut to one line.
    pub(super) fn set_properties(&mut self, list: &[Property]) -> Result<Edit, EditError> {
        if let Some(why) = crate::document::property_problem(list) {
            return Err(EditError::BadProperties(why));
        }
        let next: Vec<Property> = list
            .iter()
            .map(|p| Property::new(&p.name, &p.value))
            .collect();
        Ok(Edit::SetProperties(std::mem::replace(
            &mut self.properties,
            next,
        )))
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

    /// The edit that makes every page, including ones that appear later, use `master`
    /// (none: no master).
    pub fn assign_master_to_all_edit(&self, master: Option<MasterId>) -> Result<Edit, EditError> {
        if let Some(id) = master.filter(|id| self.master(*id).is_none()) {
            return Err(EditError::NoSuchMaster(id));
        }
        Ok(Edit::SetPageMasters(vec![master]))
    }

    /// The edit that makes page `page` use master `master` (none: no master). Only that
    /// page changes.
    pub fn assign_master_edit(
        &self,
        page: usize,
        master: Option<MasterId>,
    ) -> Result<Edit, EditError> {
        if let Some(id) = master.filter(|id| self.master(*id).is_none()) {
            return Err(EditError::NoSuchMaster(id));
        }
        // Spelt out for every page up to one past this, so the pages after it keep what
        // they used and only this page changes.
        let mut all: Vec<Option<MasterId>> =
            (0..=page + 1).map(|p| self.master_choice(p)).collect();
        all.extend(self.page_masters.iter().skip(page + 2));
        all[page] = master;
        Ok(Edit::SetPageMasters(all))
    }

    /// Give the worksheet the master a new one starts with, used by every page: "Standard",
    /// a small grey "Page 1 of 3" centred in the bottom margin. Its position follows the page
    /// setup as it is now.
    pub fn add_standard_master(&mut self) {
        let text = "Page {page} of {pages}";
        let (page_w, page_h) = self.page.size();
        let Ok((edit, id)) = self.add_master_edit("Standard") else {
            return;
        };
        let _ = self.apply(edit);
        let margin = self.page.margin();
        let width = page_w - 2.0 * margin;
        let at = Point::new(margin, page_h - margin / 2.0 - 8.0);
        let mut footer = self.new_region(
            RegionKind::Text {
                text: text.to_owned(),
            },
            at,
        );
        footer.size.w = width;
        footer.style.align = crate::document::TextAlign::Centre;
        footer.runs = vec![Run {
            len: text.chars().count() as u32,
            style: RunStyle {
                colour: Some(crate::document::Colour::rgb(0x75, 0x75, 0x75)),
                size: Some(9),
                ..RunStyle::default()
            },
        }];
        if let Ok(edit) = self.add_to_master_edit(id, vec![footer]) {
            let _ = self.apply(edit);
        }
        if let Ok(edit) = self.assign_master_to_all_edit(Some(id)) {
            let _ = self.apply(edit);
        }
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
        let old = |p: usize| self.master_choice(p);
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
        normalise_choices(next)
    }
}

//! Putting blocks on the pages and taking them off, with the edit that undoes each.

use super::{Edit, EditError};
use crate::document::{Region, RegionId, Worksheet};

impl Worksheet {
    pub(super) fn insert(&mut self, regions: &[(usize, Region)]) -> Result<Edit, EditError> {
        // Validate everything first so a bad edit changes nothing.
        let mut seen: Vec<RegionId> = Vec::new();
        let mut previous: Option<usize> = None;
        for (k, (index, region)) in regions.iter().enumerate() {
            if self.region(region.id).is_some() || seen.contains(&region.id) {
                return Err(EditError::Duplicate(region.id));
            }
            if previous.is_some_and(|p| *index <= p) {
                return Err(EditError::UnorderedIndices);
            }
            let len = self.regions.len() + k;
            if *index > len {
                return Err(EditError::BadIndex { index: *index, len });
            }
            seen.push(region.id);
            previous = Some(*index);
        }
        for (index, region) in regions {
            self.regions.insert(*index, region.clone());
        }
        Ok(Edit::DeleteRegions { ids: seen })
    }

    pub(super) fn delete(&mut self, ids: &[RegionId]) -> Result<Edit, EditError> {
        for (k, id) in ids.iter().enumerate() {
            self.unlocked(*id)?;
            if ids[..k].contains(id) {
                return Err(EditError::Duplicate(*id));
            }
            if self.index_of(*id).is_none() {
                return Err(EditError::NoSuchRegion(*id));
            }
        }
        // Remember each region with its position so the inverse can restore it.
        let mut removed: Vec<(usize, Region)> = Vec::new();
        for (index, r) in self.regions.iter().enumerate() {
            if ids.contains(&r.id) {
                removed.push((index, r.clone()));
            }
        }
        self.regions.retain(|r| !ids.contains(&r.id));
        Ok(Edit::InsertRegions { regions: removed })
    }
}

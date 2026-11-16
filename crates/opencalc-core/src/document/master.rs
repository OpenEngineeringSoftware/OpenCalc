//! Page masters: named pages of blocks that show behind the pages that use them, as in
//! a page layout program. A master holds what repeats from page to page (a banner, a title
//! block, a footer with the page number) and none of the calculation: its blocks are text,
//! shapes and pictures.
//!
//! Each page names its master (or none). The worksheet stores the choice by page number,
//! so adding, moving or removing a page must move the choices with it (`edit/pages.rs`).

use serde::{Deserialize, Serialize};

use super::{Region, RegionKind};

/// The most masters a worksheet may have.
pub const MAX_MASTERS: usize = 64;
/// The longest a master's name is, in characters.
pub const MAX_MASTER_NAME: usize = 60;

/// A master's number. Never reused within a worksheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MasterId(pub u32);

/// A page master.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Master {
    pub id: MasterId,
    pub name: String,
    /// Back to front, like a worksheet's own blocks. Positions are on one page, from its
    /// top left corner (not the page's margin).
    #[serde(default)]
    pub regions: Vec<Region>,
}

impl Master {
    /// A master with no blocks and a usable name.
    pub fn new(id: MasterId, name: &str) -> Master {
        Master {
            id,
            name: clean_name(name),
            regions: Vec::new(),
        }
    }

    /// Whether a block of this kind may be on a master. A master presents; it does not
    /// calculate.
    pub fn allows(kind: &RegionKind) -> bool {
        matches!(
            kind,
            RegionKind::Text { .. } | RegionKind::Shape(_) | RegionKind::Picture(_)
        )
    }
}

/// A name with no stray spaces or line breaks, at most [`MAX_MASTER_NAME`] characters, and
/// never empty.
pub fn clean_name(name: &str) -> String {
    let flat: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let trimmed: String = flat.trim().chars().take(MAX_MASTER_NAME).collect();
    if trimmed.is_empty() {
        "Master".to_owned()
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_cleaned_and_never_empty() {
        assert_eq!(clean_name("  Title\npage "), "Title page");
        assert_eq!(clean_name("   "), "Master");
        assert_eq!(
            clean_name(&"x".repeat(200)).chars().count(),
            MAX_MASTER_NAME
        );
    }

    #[test]
    fn a_master_presents_and_does_not_calculate() {
        assert!(Master::allows(&RegionKind::Text { text: "a".into() }));
        assert!(!Master::allows(&RegionKind::math("a := 1")));
        assert!(!Master::allows(&RegionKind::plot()));
        assert!(!Master::allows(&RegionKind::table()));
    }
}

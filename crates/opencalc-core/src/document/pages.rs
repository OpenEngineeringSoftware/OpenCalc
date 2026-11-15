//! Where pages fall. Page `k` (from 0) has its top at `k * (height + PAGE_GAP)`, so
//! there is a gap between pages that regions may cross. A region belongs to the page
//! its top is on.

use super::PageSetup;

/// Space between two pages, in document units.
pub const PAGE_GAP: f32 = 24.0;

/// The most pages a worksheet may have.
pub const MAX_PAGES: usize = 1000;

/// Which page (from 0) a region whose top is at `y` is on, given `pages` pages. The gap
/// under a page belongs to that page.
pub fn page_of(setup: &PageSetup, y: f32, pages: usize) -> usize {
    if y <= 0.0 || !y.is_finite() {
        return 0;
    }
    let stride = setup.size().1 + PAGE_GAP;
    ((y / stride).floor() as usize).min(pages.max(1) - 1)
}

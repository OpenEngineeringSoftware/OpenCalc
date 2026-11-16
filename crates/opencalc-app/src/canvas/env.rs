//! What the canvas is given besides the blocks: theme, page setup, results and views.

use opencalc_core::document::{PageSetup, RegionId};
use opencalc_core::eval::Output;

use crate::theme::Theme;
use opencalc_core::registry::UnitSystem;

/// Read-only inputs the canvas needs besides the document.
pub struct Env<'a> {
    /// The window theme: the desk, selection and overlays.
    pub theme: &'a Theme,
    /// The palette of what is drawn on a page (see `Theme::paper`).
    pub paper: &'a Theme,
    pub page: PageSetup,
    /// The worksheet's title, which a `{title}` field shows.
    pub title: &'a str,
    /// The least number of pages the worksheet keeps.
    pub min_pages: usize,
    /// Who reads what, for the reference marks; `None` when nothing is selected.
    pub refs: Option<&'a opencalc_core::eval::References>,
    pub output: &'a Output,
    /// Manual calculation and the results are out of date: draw them dimmed.
    pub stale: bool,
    pub units: UnitSystem,
    pub show_grid: bool,
    pub snap: bool,
    /// A text box elsewhere in the window (the Functions search) holds the keyboard.
    pub text_box_focus: bool,
    /// Render View: only what the export prints. No grid, margin box, labels,
    /// warnings, selection or insertion point, and nothing can be edited.
    pub render: bool,
    /// How results are shown unless a block sets its own: the worksheet's default.
    pub defaults: &'a opencalc_core::document::ResultFormat,
    /// Draft view marks blocks that have problems.
    pub show_warnings: bool,
    /// A block the Check window is pointing at, to be outlined.
    pub highlight: Option<RegionId>,
    /// Regions that hold matches for the open Find window.
    pub found: &'a crate::app::finding::Found,
    /// The page masters, and the one each page uses (see `PAGE_MASTERS.md`).
    pub masters: &'a [opencalc_core::document::Master],
    pub page_masters: &'a [Option<opencalc_core::document::MasterId>],
    /// A page master is being edited: the canvas shows it alone, as one page, and none of
    /// the document's own blocks or the other masters.
    pub master_view: bool,
    /// The worksheet's document data, which a `{name}` field shows.
    pub properties: &'a [opencalc_core::document::Property],
    /// How many pages there are, for `{pages}` and for the page a block is on. Set by
    /// whoever paints, once the count is known.
    pub page_count: std::cell::Cell<usize>,
    /// While a master is painted onto a page: that page's number from 1. A block of a page
    /// is on the page its top is on instead.
    pub on_page: std::cell::Cell<Option<usize>>,
}

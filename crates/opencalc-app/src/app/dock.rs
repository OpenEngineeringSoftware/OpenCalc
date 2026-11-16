//! The left panel: which tab it shows, and what its commands do.

use super::dispatch::Effect;
use super::state::AppState;
use crate::canvas::page;
use crate::commands::{CommandId, DockTab};

/// Space kept above a page that has been scrolled to, in screen pixels.
const TOP_GAP: f32 = 24.0;

impl AppState {
    /// The Functions tab is showing.
    pub fn show_functions(&self) -> bool {
        self.dock_open && self.dock_tab == DockTab::Functions
    }

    /// Open the left panel on `tab`. Find is only "open" while its tab shows, so the
    /// matches are marked on the page exactly then.
    pub fn show_dock_tab(&mut self, tab: DockTab) {
        self.dock_open = true;
        self.dock_tab = tab;
        self.find.open = tab == DockTab::Find;
    }

    /// Close the left panel.
    pub fn close_dock(&mut self) {
        self.dock_open = false;
        self.find.open = false;
    }

    /// Leave Find (Escape in its box): back to the pages.
    pub fn close_find(&mut self) {
        self.find.open = false;
        if self.dock_tab == DockTab::Find {
            self.dock_tab = DockTab::Pages;
        }
    }

    /// Both side panels open, on the pages and the worksheet's own settings. What the
    /// app starts with, and what "Reset layout" goes back to.
    pub fn default_layout(&mut self) {
        self.show_dock_tab(DockTab::Pages);
        // The Problems pane opens when asked for: the status bar's count, Run checks.
        self.problems_open = false;
    }
}

/// Commands of the left panel. `None`: not one of these.
pub fn dispatch_dock(state: &mut AppState, command: CommandId) -> Option<Vec<Effect>> {
    match command {
        CommandId::ViewNavigation => {
            if state.dock_open {
                state.close_dock();
            } else {
                state.show_dock_tab(state.dock_tab);
            }
        }
        CommandId::DockShow(tab) => state.show_dock_tab(tab),
        CommandId::ViewFunctions => {
            if state.show_functions() {
                state.show_dock_tab(DockTab::Pages);
            } else {
                state.show_dock_tab(DockTab::Functions);
            }
        }
        CommandId::GoToPage(k) => go_to_page(state, usize::from(k)),
        CommandId::MasterDone => {
            if let Some(i) = state.active {
                state.sheets[i].leave_master();
            }
        }
        _ => return None,
    }
    Some(Vec::new())
}

/// Scroll so that page `k` (from 0) is at the top of the view.
pub(super) fn go_to_page(state: &mut AppState, k: usize) {
    let Some(i) = state.active else { return };
    let sheet = &mut state.sheets[i];
    let top = page::page_rect(&sheet.doc.page(), k).min.y;
    sheet.view.offset.y = TOP_GAP - top * sheet.view.zoom;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::PaletteKey;

    fn state() -> AppState {
        AppState::new(PaletteKey::Neutral)
    }

    #[test]
    fn the_panel_opens_on_a_tab_and_find_is_open_only_while_its_tab_shows() {
        let mut s = state();
        assert!(!s.dock_open);
        dispatch_dock(&mut s, CommandId::DockShow(DockTab::Find));
        assert!(s.dock_open && s.find.open);
        dispatch_dock(&mut s, CommandId::DockShow(DockTab::Pages));
        assert!(
            s.dock_open && !s.find.open,
            "another tab: no matches marked"
        );
        dispatch_dock(&mut s, CommandId::DockShow(DockTab::Find));
        dispatch_dock(&mut s, CommandId::ViewNavigation);
        assert!(
            !s.dock_open && !s.find.open,
            "closing the panel closes Find"
        );
    }

    #[test]
    fn leaving_find_goes_back_to_the_pages() {
        let mut s = state();
        s.show_dock_tab(DockTab::Find);
        s.close_find();
        assert_eq!(s.dock_tab, DockTab::Pages);
        assert!(s.dock_open && !s.find.open);
    }

    #[test]
    fn functions_toggles_its_tab_and_reopens_a_closed_panel() {
        let mut s = state();
        dispatch_dock(&mut s, CommandId::ViewFunctions);
        assert!(s.show_functions());
        dispatch_dock(&mut s, CommandId::ViewFunctions);
        assert!(!s.show_functions() && s.dock_open, "back to the pages");
        s.close_dock();
        dispatch_dock(&mut s, CommandId::ViewNavigation);
        assert!(s.dock_open, "reopens on the tab it had");
    }

    #[test]
    fn the_default_layout_has_the_navigation_pane_open_and_problems_closed() {
        let mut s = state();
        s.problems_open = true;
        s.default_layout();
        assert!(s.dock_open && !s.problems_open);
        assert_eq!(s.dock_tab, DockTab::Pages);
    }
}

//! The open worksheet's page master view: which blocks are shown, and opening and leaving
//! a master. Adding and deleting blocks while one is open go to the master (`edit`).

use opencalc_core::document::{MasterId, Region, Worksheet};
use opencalc_core::edit::Edit;

use super::OpenSheet;

/// The blocks of master `view`, or the worksheet's own when no master is being edited.
pub fn shown(doc: &Worksheet, view: Option<MasterId>) -> &[Region] {
    match view {
        Some(id) => doc.master(id).map_or(&[], |m| m.regions.as_slice()),
        None => doc.regions(),
    }
}

impl OpenSheet {
    /// Put new blocks at the end of what is being edited: the page master, or the pages.
    pub(super) fn put(&mut self, regions: Vec<Region>) -> bool {
        match self.master_view {
            Some(m) => match self.doc.add_to_master_edit(m, regions) {
                Ok(edit) => self.edit(edit),
                Err(_) => false,
            },
            None => {
                let base = self.doc.regions().len();
                let regions = regions.into_iter().enumerate().map(|(n, r)| (base + n, r));
                self.edit(Edit::InsertRegions {
                    regions: regions.collect(),
                })
            }
        }
    }

    /// The blocks being edited: the page master's, or the document's own.
    pub fn shown_regions(&self) -> &[Region] {
        shown(&self.doc, self.master_view)
    }

    /// Open page master `id` for editing: the canvas shows it alone, and the selection
    /// and anything being typed are let go.
    pub fn enter_master(&mut self, id: MasterId) {
        if self.doc.master(id).is_none() {
            return;
        }
        if self.master_view.is_none() {
            self.saved_view = Some(self.view.clone());
        }
        self.master_view = Some(id);
        self.leave_selection();
        self.canvas.fit_pending = true;
        self.history.seal();
    }

    /// Go back to the document.
    pub fn leave_master(&mut self) {
        if self.master_view.take().is_none() {
            return;
        }
        self.leave_selection();
        if let Some(view) = self.saved_view.take() {
            self.view = view;
        }
        self.history.seal();
    }

    fn leave_selection(&mut self) {
        self.canvas.selection.clear();
        self.canvas.editing = None;
        self.canvas.field = None;
        self.canvas.unit_edit = None;
        self.canvas.text_sel = None;
        self.canvas.text_caret = None;
        self.canvas.cancel_gesture();
    }
}

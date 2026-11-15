//! Adding, moving and removing pages: the commands of the Page group and the Pages tab.
//! They act on the page in view. The edits are made by the worksheet (see
//! `opencalc_core::edit`); each is one undo step.

use eframe::egui::Pos2;
use opencalc_core::edit::{Edit, EditError};

use super::state::AppState;
use crate::canvas::page::page_rect;

/// Make `edit` (one undo step), then show page `show` once the next frame has laid the
/// pages out, with the insertion point at its top for writing.
fn run(state: &mut AppState, edit: Result<Edit, EditError>, show: usize) {
    let Some(i) = state.active else { return };
    let edit = match edit {
        Ok(edit) => edit,
        Err(EditError::Locked(_)) => {
            state.message(
                "Remove page",
                "Something on this page is locked. Unlock it first, then remove the page."
                    .to_owned(),
            );
            return;
        }
        Err(EditError::TooManyPages) => {
            state.message(
                "Add page",
                "A worksheet can have at most 1000 pages.".to_owned(),
            );
            return;
        }
        // Not reachable from the commands, which are only enabled when they can run.
        Err(_) => return,
    };
    let sheet = &mut state.sheets[i];
    sheet.seal();
    sheet.edit(edit);
    sheet.seal();
    sheet.canvas.selection.clear();
    sheet.canvas.editing = None;
    sheet.canvas.field = None;
    let setup = sheet.doc.page();
    sheet.canvas.insert_at = Pos2::new(
        setup.margin(),
        page_rect(&setup, show).min.y + setup.margin(),
    );
    state.page_to_show = Some(show);
}

/// A blank page after the one in view.
pub(super) fn add_page(state: &mut AppState) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let (current, total) = state.page;
    let edit = sheet.doc.insert_page_edit(current, total);
    run(state, edit, current);
}

/// The page in view, one place up (`-1`) or down (`1`). It stays in view.
pub(super) fn move_page(state: &mut AppState, by: isize) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let (current, total) = state.page;
    let from = current - 1;
    let Some(to) = from.checked_add_signed(by).filter(|to| *to < total) else {
        return;
    };
    let edit = sheet.doc.move_page_edit(from, to, total);
    run(state, edit, to);
}

/// The page in view, with what is on it. The page that follows takes its place.
pub(super) fn remove_page(state: &mut AppState) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let (current, total) = state.page;
    let at = current - 1;
    let edit = sheet.doc.remove_page_edit(at, total);
    run(state, edit, at.min(total.saturating_sub(2)));
}

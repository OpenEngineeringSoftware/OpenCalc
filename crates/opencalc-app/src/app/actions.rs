//! The small state changes that `dispatch` hands off to: unit system, page setup, separating regions, the drawing tool and zoom.

use opencalc_core::document::{PageSetup, ShapeKind};
use opencalc_core::edit::Edit;
use opencalc_core::registry::UnitSystem;

use super::state::AppState;

/// Show results in another unit system. Display only, so no recalculation; it
/// is an edit so it can be undone.
pub(super) fn set_unit_system(state: &mut AppState, system: UnitSystem) {
    if let Some(i) = state.active {
        state.sheets[i].edit(Edit::SetUnitSystem(system));
        state.sheets[i].seal();
    }
}

/// Change the active worksheet's page setup. One-off choices (paper, orientation)
/// are their own undo steps; margin changes merge while the box is being dragged.
pub(super) fn set_page(state: &mut AppState, own_step: bool, change: impl FnOnce(&mut PageSetup)) {
    if let Some(i) = state.active {
        let sheet = &mut state.sheets[i];
        let mut page = sheet.doc.page();
        change(&mut page);
        if own_step {
            sheet.seal();
        }
        sheet.edit(Edit::SetPageSetup(page));
        if own_step {
            sheet.seal();
        }
    }
}

/// Push overlapping regions apart (one undo step).
pub(super) fn separate_regions(state: &mut AppState) {
    let Some(i) = state.active else { return };
    let sheet = &mut state.sheets[i];
    match crate::canvas::separate::separate(
        sheet.doc.regions(),
        &sheet.canvas.sizes,
        sheet.canvas.grid.step(),
    ) {
        None => state.message(
            "Separate regions",
            format!(
                "There are too many regions to separate (more than {}).",
                crate::canvas::separate::MAX_REGIONS
            ),
        ),
        Some(mut moves) => {
            // A locked region stays where it is.
            moves.retain(|(id, _)| sheet.doc.region(*id).is_some_and(|r| !r.locked));
            if moves.is_empty() {
                return;
            }
            sheet.seal();
            sheet.edit(Edit::MoveRegions { moves });
            sheet.seal();
        }
    }
}

/// Pick up the drawing tool: the next drag on the canvas draws this shape.
pub(super) fn arm_pen(state: &mut AppState, kind: ShapeKind) {
    if let Some(i) = state.active {
        let canvas = &mut state.sheets[i].canvas;
        canvas.pen = Some(kind);
        canvas.editing = None;
        canvas.field = None;
    }
}

/// Set the zoom of the active worksheet (clamped by the view), about the centre.
pub(super) fn zoom_to(state: &mut AppState, zoom: f32) {
    let (centre, origin) = (state.viewport.center(), state.viewport.min);
    if let Some(i) = state.active {
        state.sheets[i].view.set_zoom_about(centre, origin, zoom);
    }
}

pub(super) fn zoom_by(state: &mut AppState, factor: f32) {
    let (centre, origin) = (state.viewport.center(), state.viewport.min);
    if let Some(i) = state.active {
        state.sheets[i].view.zoom_about(centre, origin, factor);
    }
}

/// Put a section break at the insertion point: the crosshair, or just under what is
/// selected. A new page starts there, and what was below the point moves onto it
/// (see `section_break`). One undo step. The break is selected, the view scrolled to it,
/// and the insertion point put at the top of the new page to carry on writing.
pub(super) fn add_section_break(state: &mut AppState) {
    let Some(i) = state.active else { return };
    let sheet = &mut state.sheets[i];
    let sizes = &sheet.canvas.sizes;
    let cursor_y = sheet
        .canvas
        .selection
        .iter()
        .filter_map(|id| sheet.doc.region(*id))
        .map(|r| crate::canvas::adapt::rect_of(r, sizes).max.y)
        .reduce(f32::max)
        .unwrap_or(sheet.canvas.insert_at.y);
    let setup = sheet.doc.page();
    let plan =
        super::section_break::plan(&setup, sheet.doc.regions(), sheet.doc.sections(), cursor_y);
    let mut edits = Vec::new();
    if !plan.moves.is_empty() {
        edits.push(Edit::ShiftRegions { moves: plan.moves });
    }
    edits.push(Edit::SetSections(plan.sections));
    sheet.seal();
    sheet.edit(Edit::Batch(edits));
    sheet.seal();
    let start = plan.start;
    sheet.canvas.section = sheet
        .doc
        .sections()
        .iter()
        .position(|s| s.start_page == start);
    sheet.canvas.selection.clear();
    let page = crate::canvas::page::page_rect(&setup, start);
    sheet.canvas.insert_at = eframe::egui::Pos2::new(setup.margin(), page.min.y + setup.margin());
    // The new page is usually below the screen: scroll so its marker is in view.
    let zoom = sheet.view.zoom;
    sheet.view.offset.y = (crate::canvas::page::GAP + 12.0) * zoom - page.min.y * zoom;
}

/// Remove the selected section break (one undo step).
pub(super) fn remove_section_break(state: &mut AppState) {
    let Some(i) = state.active else { return };
    let sheet = &mut state.sheets[i];
    let Some(n) = sheet.canvas.section.take() else {
        return;
    };
    let mut list = sheet.doc.sections().to_vec();
    if n < list.len() {
        list.remove(n);
        sheet.seal();
        sheet.edit(Edit::SetSections(list));
        sheet.seal();
    }
}

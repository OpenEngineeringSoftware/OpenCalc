//! The small state changes that `dispatch` hands off to: unit system, page setup, separating regions, the drawing tool and zoom.

use opencalc_core::document::{PageSetup, Section, ShapeKind};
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

/// Start a new section on the page after the one in view (the next free page if a
/// section already starts there), and select its marker. The page exists from then on.
pub(super) fn add_section_break(state: &mut AppState) {
    let Some(i) = state.active else { return };
    let mut start = state.page.0.max(1);
    let sheet = &mut state.sheets[i];
    let mut list = sheet.doc.sections().to_vec();
    while list.iter().any(|s| s.start_page == start) {
        start += 1;
    }
    list.push(Section::new("", start));
    sheet.seal();
    sheet.edit(Edit::SetSections(list));
    sheet.seal();
    sheet.canvas.section = sheet
        .doc
        .sections()
        .iter()
        .position(|s| s.start_page == start);
    sheet.canvas.selection.clear();
    // The new page is usually below the screen: scroll so its marker is in view.
    let page = crate::canvas::page::page_rect(&sheet.doc.page(), start);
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

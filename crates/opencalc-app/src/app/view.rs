//! Commands about how the worksheet is looked at and which windows are open: zoom,
//! grid and snap, page and draft view, and the Units, Page setup, Shortcuts and
//! About windows.

use super::actions::{zoom_by, zoom_to};
use super::dispatch::Effect;
use super::state::AppState;
use crate::commands::CommandId;

/// Run a view or window command. `None` means it is not one of these.
pub(super) fn dispatch_view(state: &mut AppState, command: CommandId) -> Option<Vec<Effect>> {
    use CommandId::*;
    let mut fx = Vec::new();
    match command {
        ViewZoomIn => zoom_by(state, 1.25),
        ViewZoomOut => zoom_by(state, 1.0 / 1.25),
        ViewZoom100 => zoom_to(state, 1.0),
        ZoomTo(percent) => zoom_to(state, f32::from(percent) / 100.0),
        ViewZoomFit => {
            let size = state.viewport.size();
            if let Some(i) = state.active {
                let sheet = &mut state.sheets[i];
                if let Some(bounds) = sheet.bounds() {
                    sheet.view.fit(bounds, size, 24.0);
                }
            }
        }
        ViewGrid => state.show_grid = !state.show_grid,
        ViewSnap => state.snap = !state.snap,
        ViewWarnings => state.show_warnings = !state.show_warnings,
        ViewReferences => state.show_references = !state.show_references,
        ViewResetLayout => {
            state.default_layout();
            state.layout_gen += 1;
            fx.push(Effect::ResetDockWidths);
        }
        UnitsDefine | UnitsManage => state.units_open = true,
        UnitsClose => state.units_open = false,
        // Page setup is the worksheet view of the Properties panel: open it with
        // nothing selected.
        DocPageSetup => {
            state.properties_open = true;
            state.properties_tab = crate::commands::PropertiesTab::Worksheet;
            if let Some(i) = state.active {
                state.sheets[i].canvas.selection.clear();
            }
        }
        ViewProperties => state.properties_open = !state.properties_open,
        PropertiesShow(tab) => {
            state.properties_open = true;
            state.properties_tab = tab;
            if tab == crate::commands::PropertiesTab::Problems {
                state.refresh_findings();
            }
        }
        DocPageAdd => super::pages::add_page(state),
        DocPageUp => super::pages::move_page(state, -1),
        DocPageDown => super::pages::move_page(state, 1),
        DocPageRemove => super::pages::remove_page(state),
        ViewRender => super::render::toggle(state),
        // The left panel's commands are view commands too.
        _ => return super::dock::dispatch_dock(state, command),
    }
    Some(fx)
}

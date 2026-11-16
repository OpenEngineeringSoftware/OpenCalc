//! Draft and Render view. Draft is the page with working feedback; Render is the page as
//! the export prints it, and nothing can be selected or edited there.

use super::state::AppState;

/// Switch between Draft and Render view. Going to Render lets go of whatever was selected
/// or being edited, since none of it is drawn there.
pub(super) fn toggle(state: &mut AppState) {
    state.render = !state.render;
    if state.render {
        for sheet in &mut state.sheets {
            sheet.canvas.leave_editing();
        }
    }
}

//! The Properties panel for a selected section break: its name and its own header and
//! footer. The break itself is a marker on the page (see `canvas/page_marks.rs`); this
//! is where its settings live, like the other things the panel edits.

use eframe::egui::{self, RichText, Ui};
use opencalc_core::document::{HeaderFooter, Section, MAX_SECTION_NAME};
use opencalc_core::edit::Edit;

use super::header_editor::headers;
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::theme::type_size;

/// The selected section break and its index, if that is what is selected.
pub fn selected(state: &AppState) -> Option<(usize, &Section)> {
    let sheet = state.active_sheet()?;
    let n = sheet.canvas.section?;
    Some((n, sheet.doc.sections().get(n)?))
}

/// The sections with the one at `n` changed by `f`.
fn changed(state: &AppState, n: usize, f: impl FnOnce(&mut Section)) -> Edit {
    let mut next = state
        .active_sheet()
        .map(|s| s.doc.sections().to_vec())
        .unwrap_or_default();
    if let Some(s) = next.get_mut(n) {
        f(s);
    }
    Edit::SetSections(next)
}

pub fn body(ui: &mut Ui, state: &AppState, cmds: &mut Vec<CommandId>, out: &mut Vec<CanvasCmd>) {
    let Some((n, section)) = selected(state) else {
        return;
    };
    ui.label(
        RichText::new(format!(
            "Starts on page {}. Drag the line on the page between blocks to change what is above and below it.",
            section.start_page + 1
        ))
        .size(type_size::SMALL)
        .color(state.theme.text_weak),
    );
    ui.add_space(6.0);
    ui.label("Name (shown as {section} in headers)");
    let mut name = section.name.clone();
    let field = ui.add(
        egui::TextEdit::singleline(&mut name)
            .id_salt("section-name")
            .hint_text("e.g. Appendix")
            .desired_width(f32::INFINITY)
            .char_limit(MAX_SECTION_NAME),
    );
    if field.changed() {
        out.push(CanvasCmd::Edit(changed(state, n, |s| s.name = name)));
    }
    if field.lost_focus() {
        out.push(CanvasCmd::Seal);
    }
    ui.add_space(6.0);
    let mut own = section.headers.is_some();
    if ui.checkbox(&mut own, "Own header and footer").changed() {
        out.push(CanvasCmd::Edit(changed(state, n, |s| {
            s.headers = own.then(HeaderFooter::default);
        })));
        out.push(CanvasCmd::Seal);
    }
    if let Some(h) = &section.headers {
        let commit = |next: HeaderFooter| changed(state, n, |s| s.headers = Some(next));
        headers(ui, state, "section", h, &commit, out);
    }
    ui.add_space(10.0);
    if ui.button("Remove section break").clicked() {
        cmds.push(CommandId::DocSectionRemove);
    }
}

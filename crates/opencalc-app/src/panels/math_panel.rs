//! The Math tab of the Properties panel: how the selected math blocks show their results.
//!
//! The worksheet has a default notation and number of decimals (its own tab). Here a
//! block can override either, or both, and the unit it shows its result in. What is left
//! at "Worksheet" follows the worksheet if that changes. The ribbon's Format buttons make
//! the same overrides; this shows what they are.

use eframe::egui::{self, RichText, Ui};
use opencalc_core::document::{Notation, ResultFormat, MAX_DECIMALS};
use opencalc_core::edit::Edit;

use super::controls::combo;
use crate::app::{formatting, AppState};
use crate::canvas::CanvasCmd;
use crate::theme::type_size;

/// Whether the selection is math blocks only, all free to change (so there is something
/// to set).
pub fn selected(state: &AppState) -> bool {
    let Some(sheet) = state.active_sheet() else {
        return false;
    };
    let n = sheet.canvas.selection.len();
    n > 0 && formatting::selected_formats(state).len() == n
}

/// The name of a notation, for a list and for saying what the worksheet has.
pub fn notation_label(n: Notation) -> &'static str {
    match n {
        Notation::General => "General",
        Notation::Scientific => "Scientific",
        Notation::Engineering => "Engineering",
    }
}

/// "Automatic" or the count: what the worksheet's decimals say.
pub fn decimals_label(d: Option<u8>) -> String {
    d.map_or_else(|| "Automatic".to_owned(), |n| n.to_string())
}

fn apply(
    edits: &mut Vec<CanvasCmd>,
    state: &AppState,
    change: impl Fn(ResultFormat) -> ResultFormat,
) {
    let changed: Vec<Edit> = formatting::selected_formats(state)
        .into_iter()
        .map(|(id, f)| Edit::SetResultFormat {
            id,
            format: change(f),
        })
        .collect();
    edits.push(CanvasCmd::Edit(Edit::Batch(changed)));
}

pub fn body(ui: &mut Ui, state: &AppState, edits: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let formats = formatting::selected_formats(state);
    let Some((_, first)) = formats.first().cloned() else {
        return;
    };
    let base = sheet.doc.result_defaults();
    ui.label(
        RichText::new("RESULT")
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
    ui.label(
        RichText::new("What is left at Worksheet follows the worksheet's setting.")
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
    ui.add_space(4.0);
    egui::Grid::new("math-result")
        .num_columns(2)
        .spacing([16.0, 8.0])
        .show(ui, |ui| {
            ui.label("Notation");
            let worksheet = format!("Worksheet ({})", notation_label(base.notation()));
            let mut options = vec![(None, worksheet)];
            for n in [
                Notation::General,
                Notation::Scientific,
                Notation::Engineering,
            ] {
                options.push((Some(n), notation_label(n).to_owned()));
            }
            let current = first.notation_override();
            let mut chosen = current;
            combo(ui, "math-notation", &mut chosen, &options);
            if chosen != current {
                apply(edits, state, |f| f.with_notation_override(chosen));
                edits.push(CanvasCmd::Seal);
            }
            ui.end_row();

            ui.label("Decimals");
            let worksheet = format!("Worksheet ({})", decimals_label(base.decimals()));
            let mut options = vec![(None, worksheet)];
            options.extend((0..=MAX_DECIMALS).map(|n| (Some(n), n.to_string())));
            let current = first.decimals();
            let mut chosen = current;
            combo(ui, "math-decimals", &mut chosen, &options);
            if chosen != current {
                apply(edits, state, |f| f.with_decimals(chosen));
                edits.push(CanvasCmd::Seal);
            }
            ui.end_row();

            ui.label("Show in unit");
            let mut text = first
                .custom_unit()
                .or(first.unit().map(|u| u.symbol()))
                .unwrap_or("")
                .to_owned();
            let field = egui::TextEdit::singleline(&mut text)
                .hint_text("automatic")
                .desired_width(140.0);
            if ui.add(field).changed() {
                apply(edits, state, |f| f.with_custom_unit(Some(text.clone())));
            }
            ui.end_row();
        });
    ui.add_space(6.0);
    let overridden = formats.iter().any(|(_, f)| !f.is_default());
    if ui
        .add_enabled(overridden, egui::Button::new("Reset to worksheet settings"))
        .clicked()
    {
        apply(edits, state, |_| ResultFormat::default());
        edits.push(CanvasCmd::Seal);
    }
}

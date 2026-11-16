//! How results are shown: the Math tab's Result group (an override per block) and the
//! Worksheet tab's Results group (the worksheet's default, which a block left at "Same as
//! worksheet" follows).

use eframe::egui::Ui;
use opencalc_core::document::{Notation, ResultFormat, MAX_DECIMALS};
use opencalc_core::edit::Edit;

use super::kit;
use crate::app::{formatting, AppState};
use crate::canvas::CanvasCmd;
use crate::theme::Theme;

const LABEL_W: f32 = 58.0;

const NOTATIONS: [Notation; 3] = [
    Notation::General,
    Notation::Scientific,
    Notation::Engineering,
];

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
    out: &mut Vec<CanvasCmd>,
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
    out.push(CanvasCmd::Edit(Edit::Batch(changed)));
    out.push(CanvasCmd::Seal);
}

/// What choosing notation `n` in the Result group does: every selected result shows it
/// (`None`: as the worksheet says), as one undo step.
pub fn notation_edit(state: &AppState, n: Option<Notation>) -> Vec<CanvasCmd> {
    let mut out = Vec::new();
    apply(&mut out, state, |f| f.with_notation_override(n));
    out
}

/// Notation and decimals of the selected results, each "Same as worksheet" or its own, and
/// a way back to the worksheet's.
pub fn result(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let formats = formatting::selected_formats(state);
    let Some((_, first)) = formats.first().cloned() else {
        return;
    };
    let base = sheet.doc.result_defaults();
    let worksheet = |own: String| format!("Worksheet ({own})");
    let notations: Vec<Option<Notation>> =
        std::iter::once(None).chain(NOTATIONS.map(Some)).collect();
    let picked = kit::labelled(ui, theme, "Notation", LABEL_W, |ui| {
        kit::choose(
            ui,
            theme,
            "math-notation",
            first.notation_override(),
            &notations,
            &|n| {
                n.map_or_else(
                    || worksheet(notation_label(base.notation()).into()),
                    |n| notation_label(n).to_owned(),
                )
            },
        )
    });
    if let Some(n) = picked {
        out.extend(notation_edit(state, n));
    }
    let decimals: Vec<Option<u8>> = std::iter::once(None)
        .chain((0..=MAX_DECIMALS).map(Some))
        .collect();
    let picked = kit::labelled(ui, theme, "Decimals", LABEL_W, |ui| {
        kit::choose(
            ui,
            theme,
            "math-decimals",
            first.decimals(),
            &decimals,
            &|d| {
                d.map_or_else(
                    || worksheet(decimals_label(base.decimals())),
                    |d| d.to_string(),
                )
            },
        )
    });
    if let Some(d) = picked {
        apply(out, state, |f| f.with_decimals(d));
    }
    let overridden = formats.iter().any(|(_, f)| !f.is_default());
    kit::row(ui, |ui| {
        ui.add_space(LABEL_W + 4.0);
        let tip = "Show the result as the worksheet says (Worksheet > Results)";
        if kit::button(
            ui,
            theme,
            crate::icons::RESET,
            "Same as worksheet",
            overridden,
            tip,
        )
        .clicked()
            && overridden
        {
            apply(out, state, |_| ResultFormat::default());
        }
    });
}

/// The worksheet's default notation and decimals.
pub fn worksheet(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let now = sheet.doc.result_defaults();
    let mut set = |next: ResultFormat| {
        out.push(CanvasCmd::Edit(Edit::SetResultDefaults(next)));
        out.push(CanvasCmd::Seal);
    };
    let picked = kit::labelled(ui, theme, "Notation", LABEL_W, |ui| {
        kit::choose(
            ui,
            theme,
            "worksheet-notation",
            now.notation(),
            &NOTATIONS,
            &|n| notation_label(n).to_owned(),
        )
    });
    if let Some(n) = picked {
        // Plain numbers are what a worksheet shows when it sets nothing.
        let own = (n != Notation::General).then_some(n);
        set(now.clone().with_notation_override(own));
    }
    let decimals: Vec<Option<u8>> = std::iter::once(None)
        .chain((0..=MAX_DECIMALS).map(Some))
        .collect();
    let picked = kit::labelled(ui, theme, "Decimals", LABEL_W, |ui| {
        kit::choose(
            ui,
            theme,
            "worksheet-decimals",
            now.decimals(),
            &decimals,
            &|d| decimals_label(d),
        )
    });
    if let Some(d) = picked {
        set(now.clone().with_decimals(d));
    }
    kit::note(ui, theme, "A math region can set its own.");
}

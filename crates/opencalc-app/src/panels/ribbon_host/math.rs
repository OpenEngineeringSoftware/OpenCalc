//! How results are shown: the Math tab's Result group (an override per block, and the unit)
//! and the Worksheet tab's Results group (the worksheet's default, which a block left at
//! "Worksheet (...)" follows).

use eframe::egui::Ui;
use opencalc_core::document::{Notation, ResultFormat, MAX_DECIMALS};
use opencalc_core::edit::Edit;

use super::kit;
use crate::app::{formatting, AppState};
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::ribbon::CommandSource;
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

/// Notation and decimals of the selected results, each "Worksheet (...)" or its own, and the
/// unit they are shown in.
pub fn result(
    ui: &mut Ui,
    state: &AppState,
    theme: &Theme,
    cmds: &mut Vec<CommandId>,
    out: &mut Vec<CanvasCmd>,
) {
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
    kit::labelled(ui, theme, "Unit", LABEL_W, |ui| {
        unit(ui, state, theme, &first, cmds)
    });
}

/// The unit the selected results are shown in: "Automatic (kN)" while the result picks its
/// own, else the unit chosen; the list offers Automatic and then the units of its kind.
fn unit(
    ui: &mut Ui,
    state: &AppState,
    theme: &Theme,
    first: &ResultFormat,
    cmds: &mut Vec<CommandId>,
) {
    let (choices, shown) = formatting::unit_menu(state);
    let automatic = first.unit().is_none() && first.custom_unit().is_none();
    let face = match (&shown, automatic) {
        (Some(u), true) => format!("Automatic ({u})"),
        (Some(u), false) => u.clone(),
        (None, _) => "Automatic".to_owned(),
    };
    let mut chosen = None;
    let tip = "The unit the result is shown in. Automatic picks a readable one.";
    let enabled = !choices.is_empty() || shown.is_some();
    ui.add_enabled_ui(enabled, |ui| {
        kit::dropdown(ui, theme, "math-unit", &face, |ui| {
            if ui.selectable_label(automatic, "Automatic").clicked() {
                chosen = Some(CommandId::UnitsDisplayReset);
            }
            for c in &choices {
                let on = !automatic && shown.as_deref() == Some(c.label());
                if ui.selectable_label(on, c.label()).clicked() {
                    chosen = Some(*c);
                }
            }
        })
        .on_hover_text(tip);
    })
    .response
    .on_disabled_hover_text("This result has no unit to choose");
    cmds.extend(chosen);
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
}

/// The unit system results are worked out in, and the worksheet's own units.
pub fn units(
    ui: &mut Ui,
    state: &AppState,
    theme: &Theme,
    registry: &dyn CommandSource,
    cmds: &mut Vec<CommandId>,
) {
    let Some(now) = state.unit_system_command() else {
        return;
    };
    let systems = [
        CommandId::UnitsSi,
        CommandId::UnitsUscs,
        CommandId::UnitsCgs,
    ];
    let picked = kit::labelled(ui, theme, "System", 48.0, |ui| {
        kit::choose(ui, theme, "worksheet-units", now, &systems, &|c| {
            c.label().to_owned()
        })
    });
    cmds.extend(picked);
    kit::command(ui, theme, registry, CommandId::UnitsDefine, cmds);
    kit::command(ui, theme, registry, CommandId::UnitsManage, cmds);
}

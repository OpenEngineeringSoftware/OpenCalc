//! The table panel: appears in the Properties side panel while
//! one table region is selected. It holds the table's name, the heading and unit
//! of each column and every cell, and buttons to add and remove rows and columns.
//! Like every panel it reads the document and only asks for edits.

use eframe::egui::{self, RichText, Ui};
use opencalc_core::document::{RegionId, RegionKind, TableSpec, MAX_COLUMNS};
use opencalc_core::edit::Edit;

use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::theme::{type_size, Theme};
use crate::widgets;

/// The single selected table region, if that is what is selected.
pub fn selected_table(state: &AppState) -> Option<(RegionId, &TableSpec)> {
    let sheet = state.active_sheet()?;
    let [id] = sheet.canvas.selection.as_slice() else {
        return None;
    };
    match &sheet.doc.region(*id)?.kind {
        RegionKind::Table(spec) => Some((*id, spec)),
        _ => None,
    }
}

/// The fields of the selected table, if a table is what is selected.
pub fn body(ui: &mut Ui, state: &AppState, cmds: &mut Vec<CommandId>, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_table(state) else {
        return;
    };
    editor(ui, state, id, spec, cmds, out);
}

/// Replace the table with `spec`, as one undo step.
fn send(out: &mut Vec<CanvasCmd>, id: RegionId, spec: TableSpec) {
    out.push(CanvasCmd::Edit(Edit::SetTable {
        id,
        spec: Box::new(spec),
    }));
    out.push(CanvasCmd::Seal);
}

/// What a table box shows: its text, its width and the hint of an empty one.
struct Shown<'a> {
    text: &'a str,
    width: f32,
    hint: &'a str,
}

/// A one-line text box. Each keystroke is an edit; losing focus ends the run, so a
/// whole entry is one undo step.
fn entry(
    ui: &mut Ui,
    theme: &Theme,
    out: &mut Vec<CanvasCmd>,
    id: RegionId,
    shown: Shown<'_>,
    make: &dyn Fn(&str) -> TableSpec,
) {
    let Shown { text, width, hint } = shown;
    let mut buffer = text.to_owned();
    let field = egui::TextEdit::singleline(&mut buffer)
        .desired_width(width)
        .hint_text(hint)
        .char_limit(opencalc_core::document::MAX_TABLE_TEXT);
    let response = if width.is_finite() {
        widgets::edit_sized(ui, theme, width, field)
    } else {
        widgets::edit(ui, theme, field)
    };
    if response.changed() {
        out.push(CanvasCmd::Edit(Edit::SetTable {
            id,
            spec: Box::new(make(&buffer)),
        }));
    }
    if response.lost_focus() {
        out.push(CanvasCmd::Seal);
    }
}

fn editor(
    ui: &mut Ui,
    state: &AppState,
    id: RegionId,
    spec: &TableSpec,
    cmds: &mut Vec<CommandId>,
    out: &mut Vec<CanvasCmd>,
) {
    let weak = |ui: &mut Ui, text: &str| {
        ui.label(
            RichText::new(text)
                .size(type_size::SMALL)
                .color(state.theme.text_weak),
        );
    };
    let theme = &state.theme;
    weak(ui, "Name (the table defines this)");
    entry(
        ui,
        theme,
        out,
        id,
        Shown {
            text: &spec.name,
            width: f32::INFINITY,
            hint: "e.g. loads",
        },
        &|t| spec.clone().with_name(t),
    );
    ui.add_space(6.0);
    weak(ui, "Heading and unit of each column, then the numbers");
    // The cells share the panel's width, whatever the number of columns.
    let cell_w = ((ui.available_width() - 4.0 * spec.cols() as f32) / spec.cols().max(1) as f32)
        .clamp(48.0, 120.0);
    egui::Grid::new(("table-grid", id.0))
        .spacing([4.0, 4.0])
        .show(ui, |ui| {
            for (j, c) in spec.columns.iter().enumerate() {
                ui.vertical(|ui| {
                    entry(
                        ui,
                        theme,
                        out,
                        id,
                        Shown {
                            text: &c.header,
                            width: cell_w,
                            hint: "heading",
                        },
                        &|t| spec.clone().with_header(j, t),
                    );
                    entry(
                        ui,
                        theme,
                        out,
                        id,
                        Shown {
                            text: &c.unit,
                            width: cell_w,
                            hint: "unit",
                        },
                        &|t| spec.clone().with_unit(j, t),
                    );
                });
            }
            ui.end_row();
            for (i, row) in spec.rows.iter().enumerate() {
                for (j, cell) in row.iter().enumerate() {
                    entry(
                        ui,
                        theme,
                        out,
                        id,
                        Shown {
                            text: cell,
                            width: cell_w,
                            hint: "",
                        },
                        &|t| spec.clone().with_cell(i, j, t),
                    );
                }
                ui.end_row();
            }
        });
    ui.add_space(6.0);
    let full = spec.rows.len() * spec.cols() >= opencalc_core::document::MAX_CELLS;
    // Commands in pairs, so every button is the same width.
    let button = |ui: &mut Ui, on: bool, text: &str, tip: &str| {
        ui.add_enabled_ui(on, |ui| widgets::secondary_button(ui, theme, text))
            .inner
            .on_hover_text(tip)
            .clicked()
    };
    egui::Grid::new(("table-actions", id.0))
        .num_columns(2)
        .spacing([4.0, 4.0])
        .show(ui, |ui| {
            if button(ui, !full, "Add row", "Add a row at the end") {
                send(out, id, spec.clone().with_row_added());
            }
            if button(
                ui,
                spec.row_count() > 1,
                "Remove row",
                "Remove the last row",
            ) {
                send(out, id, spec.clone().with_row_removed(spec.row_count() - 1));
            }
            ui.end_row();
            if button(
                ui,
                spec.cols() < MAX_COLUMNS && !full,
                "Add column",
                "Add a column at the end",
            ) {
                send(out, id, spec.clone().with_column_added());
            }
            if button(
                ui,
                spec.cols() > 1,
                "Remove column",
                "Remove the last column",
            ) {
                send(out, id, spec.clone().with_column_removed(spec.cols() - 1));
            }
            ui.end_row();
            if button(ui, true, "Import CSV...", "Fill the table from a CSV file") {
                cmds.push(CommandId::TableImportCsv);
            }
            if button(ui, true, "Export CSV...", "Save the table as a CSV file") {
                cmds.push(CommandId::TableExportCsv);
            }
            ui.end_row();
        });
}

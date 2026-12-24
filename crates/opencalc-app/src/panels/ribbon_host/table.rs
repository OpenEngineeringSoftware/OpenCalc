//! The Table tab's Table and Column groups: the name the table defines, and the heading and
//! unit of one column. The cells are typed on the page (`canvas::table_edit`); the column
//! here is the one being typed in, or the one picked in the group.

use eframe::egui::{self, Id, Ui};
use opencalc_core::document::{RegionId, RegionKind, TableSpec, MAX_TABLE_TEXT};
use opencalc_core::edit::Edit;

use super::{kit, single};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::theme::Theme;

const LABEL_W: f32 = 50.0;

/// The single selected table region, if that is what is selected.
pub fn selected_table(state: &AppState) -> Option<(RegionId, &TableSpec)> {
    single(state, |k| match k {
        RegionKind::Table(spec) => Some(&**spec),
        _ => None,
    })
}

/// A cell of a table is being typed in (Edit cells shows lit).
pub fn typing(state: &AppState) -> bool {
    state
        .active_sheet()
        .is_some_and(|s| s.canvas.table_cell.is_some())
}

/// The column the Column group shows: the one whose cell is being typed in, else the one
/// picked last, else the first.
pub fn current_column(ui: &Ui, state: &AppState, id: RegionId, spec: &TableSpec) -> usize {
    let typing = state
        .active_sheet()
        .and_then(|s| s.canvas.table_cell)
        .filter(|c| c.id == id)
        .map(|c| c.col);
    let picked = ui
        .ctx()
        .data(|d| d.get_temp::<usize>(Id::new(("table-column", id.0))));
    typing
        .or(picked)
        .unwrap_or(0)
        .min(spec.cols().saturating_sub(1))
}

/// One text field of the table: each keystroke is an edit, and losing focus ends the run.
fn entry(
    ui: &mut Ui,
    theme: &Theme,
    out: &mut Vec<CanvasCmd>,
    id: RegionId,
    (salt, now, hint): (&str, &str, &str),
    make: &dyn Fn(&str) -> TableSpec,
) -> egui::Response {
    let mut buffer = now.to_owned();
    let r = kit::field(ui, theme, (salt, id.0), &mut buffer, hint, MAX_TABLE_TEXT);
    if r.changed() {
        out.push(CanvasCmd::Edit(Edit::SetTable {
            id,
            spec: Box::new(make(&buffer)),
        }));
    }
    if r.lost_focus() {
        out.push(CanvasCmd::Seal);
    }
    r
}

/// The name the table defines, and its size.
pub fn name(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_table(state) else {
        return;
    };
    kit::labelled(ui, theme, "Name", LABEL_W, |ui| {
        entry(
            ui,
            theme,
            out,
            id,
            ("table-name", &spec.name, "e.g. loads"),
            &|t| spec.clone().with_name(t),
        )
        .on_hover_text("The name the table defines: use it in calculations, as loads[1, 2]");
    });
    let size = format!("{} rows, {} columns", spec.row_count(), spec.cols());
    kit::note(ui, theme, &size);
}

/// The heading and unit of one column.
pub fn column(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_table(state) else {
        return;
    };
    let j = current_column(ui, state, id, spec);
    let label = |n: usize| match spec.columns.get(n).map(|c| c.header.trim()) {
        Some(h) if !h.is_empty() => format!("{}: {h}", n + 1),
        _ => format!("Column {}", n + 1),
    };
    let columns: Vec<usize> = (0..spec.cols()).collect();
    let picked = kit::labelled(ui, theme, "Column", LABEL_W, |ui| {
        kit::choose(ui, theme, ("table-column-pick", id.0), j, &columns, &label)
    });
    if let Some(n) = picked {
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new(("table-column", id.0)), n));
    }
    let Some(c) = spec.columns.get(j) else {
        return;
    };
    kit::labelled(ui, theme, "Heading", LABEL_W, |ui| {
        let salt = format!("table-heading-{j}");
        entry(ui, theme, out, id, (&salt, &c.header, "heading"), &|t| {
            spec.clone().with_header(j, t)
        })
    });
    kit::labelled(ui, theme, "Unit", LABEL_W, |ui| {
        let salt = format!("table-unit-{j}");
        entry(ui, theme, out, id, (&salt, &c.unit, "e.g. kN"), &|t| {
            spec.clone().with_unit(j, t)
        })
    });
}

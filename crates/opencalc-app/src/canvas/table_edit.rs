//! Typing a table's cells on the page (`docs/UI_STRUCTURE.md`: the page is where you type).
//!
//! Double-click a cell, or press Enter or F2 on a selected table, and that cell becomes a
//! text box in place. Tab and Shift+Tab move along the row (Tab past the last cell adds a
//! row), Enter and the up and down arrows move down and up, Escape or a click elsewhere
//! ends. Each cell is one undo step. The table's structure (rows, columns, headings, units)
//! is on the ribbon's Table tab.

use eframe::egui::{
    Align, Color32, Id, Key, Modifiers, Rect, Response, Stroke, StrokeKind, TextEdit, Ui, UiBuilder,
};
use opencalc_core::document::{Region, RegionId, RegionKind, TableSpec, MAX_CELLS, MAX_TABLE_TEXT};
use opencalc_core::edit::Edit;

use super::table::Layout;
use super::{CanvasCmd, CanvasUi, Env};

/// A cell of a table: which table, which row, which column (both from 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableCell {
    pub id: RegionId,
    pub row: usize,
    pub col: usize,
}

impl CanvasUi {
    /// Select the table and start typing in `cell`.
    pub fn start_table_cell(&mut self, cell: TableCell) {
        self.selection = vec![cell.id];
        self.editing = Some(cell.id);
        self.table_cell = Some(cell);
        self.focus_edit = true;
        self.armed = false;
    }
}

/// The cell under the screen point `p` of a table whose top left is `top_left`.
pub(super) fn cell_at(
    ui: &Ui,
    spec: &TableSpec,
    top_left: eframe::egui::Pos2,
    zoom: f32,
    p: eframe::egui::Pos2,
) -> Option<(usize, usize)> {
    Layout::measure(ui, spec, zoom).cell_at(top_left, spec.row_count(), p)
}

/// Where a key moves the cell being typed in: `None` when it does not.
fn step(spec: &TableSpec, row: usize, col: usize, key: Key, shift: bool) -> Option<(usize, usize)> {
    let (rows, cols) = (spec.row_count(), spec.cols());
    match (key, shift) {
        (Key::Tab, false) if col + 1 < cols => Some((row, col + 1)),
        (Key::Tab, false) => Some((row + 1, 0)),
        (Key::Tab, true) if col > 0 => Some((row, col - 1)),
        (Key::Tab, true) if row > 0 => Some((row - 1, cols.saturating_sub(1))),
        (Key::Enter | Key::ArrowDown, false) if row + 1 < rows => Some((row + 1, col)),
        (Key::ArrowUp, false) if row > 0 => Some((row - 1, col)),
        _ => None,
    }
}

/// The in-place editor of a table cell. Gives the editor's response and the edit its typing
/// made; `None` when there is nothing to edit.
pub(super) fn edit(
    ui: &mut Ui,
    env: &Env,
    r: &Region,
    screen: Rect,
    zoom: f32,
    st: &mut CanvasUi,
    cmds: &mut Vec<CanvasCmd>,
) -> Option<(Response, Option<Edit>)> {
    let RegionKind::Table(spec) = &r.kind else {
        return None;
    };
    let mut cell = st
        .table_cell
        .filter(|c| c.id == r.id && c.row < spec.row_count() && c.col < spec.cols())
        .unwrap_or(TableCell {
            id: r.id,
            row: 0,
            col: 0,
        });
    let mut spec: TableSpec = (**spec).clone();
    let focused = |cell: TableCell| ui.memory(|m| m.has_focus(widget_id(cell)));
    if focused(cell) && !st.focus_edit {
        // Shift+Tab first: a key asked for with no modifiers also matches it with Shift.
        let pressed = [
            (Key::Tab, true),
            (Key::Tab, false),
            (Key::Enter, false),
            (Key::ArrowDown, false),
            (Key::ArrowUp, false),
        ]
        .into_iter()
        .find_map(|(key, shift)| {
            let mods = if shift {
                Modifiers::SHIFT
            } else {
                Modifiers::NONE
            };
            let to = step(&spec, cell.row, cell.col, key, shift)?;
            ui.input_mut(|i| i.consume_key(mods, key)).then_some(to)
        });
        if let Some((row, col)) = pressed {
            // Tab past the last cell starts a new row, as in a word processor's table.
            if row >= spec.row_count() && (row + 1) * spec.cols() <= MAX_CELLS {
                spec = spec.with_row_added();
                cmds.push(CanvasCmd::Seal);
                cmds.push(CanvasCmd::Edit(Edit::SetTable {
                    id: r.id,
                    spec: Box::new(spec.clone()),
                }));
            }
            if row < spec.row_count() {
                cmds.push(CanvasCmd::Seal);
                cell = TableCell { row, col, ..cell };
                st.focus_edit = true;
            }
        }
    }
    st.table_cell = Some(cell);
    let rect = Layout::measure(ui, &spec, zoom).cell(screen.min, cell.row, cell.col)?;
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, Color32::WHITE);
    painter.rect_filled(rect, 0.0, env.paper.selection.gamma_multiply(0.08));
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(1.5_f32, env.paper.selection),
        StrokeKind::Inside,
    );
    let mut text = spec.rows[cell.row][cell.col].clone();
    let pad = 7.0 * zoom;
    let inner = rect.shrink2(eframe::egui::vec2(pad * 0.5, 0.0));
    let resp = ui
        .scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            let v = ui.visuals_mut();
            v.override_text_color = Some(env.paper.text);
            v.extreme_bg_color = Color32::TRANSPARENT;
            v.selection.bg_fill = env.paper.selection.gamma_multiply(0.3);
            v.selection.stroke = Stroke::NONE;
            let size = crate::theme::type_size::BODY * zoom;
            ui.add_sized(
                inner.size(),
                TextEdit::singleline(&mut text)
                    .id(widget_id(cell))
                    .font(eframe::egui::FontId::proportional(size))
                    .horizontal_align(Align::RIGHT)
                    .frame(false)
                    .margin(eframe::egui::Margin::ZERO)
                    .char_limit(MAX_TABLE_TEXT),
            )
        })
        .inner;
    let change = resp.changed().then(|| Edit::SetTable {
        id: r.id,
        spec: Box::new(spec.clone().with_cell(cell.row, cell.col, &text)),
    });
    Some((resp, change))
}

fn widget_id(cell: TableCell) -> Id {
    Id::new(("table-cell", cell.id.0, cell.row, cell.col))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(rows: usize, cols: usize) -> TableSpec {
        TableSpec {
            rows: vec![vec![String::new(); cols]; rows],
            columns: vec![Default::default(); cols],
            ..TableSpec::default()
        }
    }

    #[test]
    fn tab_goes_along_the_row_then_to_the_next_and_shift_tab_comes_back() {
        let t = table(2, 3);
        assert_eq!(step(&t, 0, 0, Key::Tab, false), Some((0, 1)));
        assert_eq!(step(&t, 0, 2, Key::Tab, false), Some((1, 0)));
        assert_eq!(step(&t, 1, 0, Key::Tab, true), Some((0, 2)));
        assert_eq!(step(&t, 0, 0, Key::Tab, true), None);
        assert_eq!(
            step(&t, 1, 2, Key::Tab, false),
            Some((2, 0)),
            "past the last cell: a new row"
        );
    }

    #[test]
    fn enter_and_the_arrows_go_down_and_up_and_stop_at_the_ends() {
        let t = table(2, 2);
        assert_eq!(step(&t, 0, 1, Key::Enter, false), Some((1, 1)));
        assert_eq!(step(&t, 1, 1, Key::Enter, false), None);
        assert_eq!(step(&t, 1, 0, Key::ArrowUp, false), Some((0, 0)));
        assert_eq!(step(&t, 0, 0, Key::ArrowUp, false), None);
    }
}

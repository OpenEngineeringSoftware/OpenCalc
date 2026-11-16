//! Commands of the contextual tabs that act on the selected block (a picture, a table, a
//! plot) and of the Page tab's Master group and the Master tab. Each change is an ordinary
//! edit of its own undo step.

use opencalc_core::document::{RegionId, RegionKind, TableSpec};
use opencalc_core::edit::Edit;

use super::dispatch::Effect;
use super::state::AppState;
use crate::canvas::TableCell;
use crate::commands::CommandId;
use crate::sheet::OpenSheet;

/// Run one of these commands. `None`: not one of them.
pub fn dispatch_blocks(state: &mut AppState, command: CommandId) -> Option<Vec<Effect>> {
    use CommandId::*;
    let mut fx = Vec::new();
    match command {
        PictureRemove => {
            if let Some((sheet, id, RegionKind::Picture(spec))) = selected(state) {
                let spec = Box::new(spec.cleared());
                one_step(sheet, Edit::SetPicture { id, spec });
            }
        }
        TableRowAdd | TableRowRemove | TableColumnAdd | TableColumnRemove => {
            change_table(state, command, &mut fx);
        }
        TableEditCells => {
            if let Some((sheet, id, RegionKind::Table(_))) = selected(state) {
                let cell = sheet.canvas.table_cell.filter(|c| c.id == id);
                sheet
                    .canvas
                    .start_table_cell(cell.unwrap_or(TableCell { id, row: 0, col: 0 }));
            }
        }
        PlotExplore => {
            if let Some((_, id, RegionKind::Plot(_))) = selected(state) {
                fx.push(Effect::ExplorePlot(id));
            }
        }
        PageEditMaster => edit_master(state),
        PageNewMaster => new_master(state),
        PageMasterToAll => {
            let page = state.page.0.saturating_sub(1);
            if let Some(sheet) = state.active.map(|i| &mut state.sheets[i]) {
                let current = sheet.doc.master_of_page(page).map(|m| m.id);
                if let Ok(edit) = sheet.doc.assign_master_to_all_edit(current) {
                    one_step(sheet, edit);
                }
            }
        }
        MasterDelete => {
            if let Some(sheet) = state.active.map(|i| &mut state.sheets[i]) {
                if let Some(id) = sheet.master_view {
                    if let Ok(edit) = sheet.doc.remove_master_edit(id) {
                        sheet.leave_master();
                        one_step(sheet, edit);
                    }
                }
            }
        }
        _ => return None,
    }
    Some(fx)
}

/// The worksheet in view, its one selected block and that block's kind.
fn selected(state: &mut AppState) -> Option<(&mut OpenSheet, RegionId, RegionKind)> {
    let sheet = state.active.map(|i| &mut state.sheets[i])?;
    let [id] = sheet.canvas.selection.as_slice() else {
        return None;
    };
    let id = *id;
    let kind = sheet.doc.region(id)?.kind.clone();
    Some((sheet, id, kind))
}

/// Apply `edit` as an undo step of its own.
fn one_step(sheet: &mut OpenSheet, edit: Edit) {
    sheet.seal();
    sheet.edit(edit);
    sheet.seal();
}

/// Insert or delete a row or column of the selected table: next to the cell being typed in,
/// else at the end.
fn change_table(state: &mut AppState, command: CommandId, fx: &mut Vec<Effect>) {
    let Some((sheet, id, RegionKind::Table(spec))) = selected(state) else {
        return;
    };
    let cell = sheet.canvas.table_cell.filter(|c| c.id == id);
    let (next, moved) = table_change(&spec, command, cell);
    if next == *spec {
        return;
    }
    let before = sheet.doc.eval_revision();
    one_step(
        sheet,
        Edit::SetTable {
            id,
            spec: Box::new(next),
        },
    );
    if let Some(c) = moved {
        sheet.canvas.table_cell = Some(c);
    }
    if sheet.doc.eval_revision() != before {
        fx.push(Effect::Recalculate);
    }
}

/// The table after `command`, and where the cell being typed in moves to.
fn table_change(
    spec: &TableSpec,
    command: CommandId,
    cell: Option<TableCell>,
) -> (TableSpec, Option<TableCell>) {
    let t = spec.clone();
    let (row, col) = cell.map_or((t.row_count(), t.cols()), |c| (c.row + 1, c.col + 1));
    let last = |n: usize| n.saturating_sub(1);
    let next = match command {
        CommandId::TableRowAdd => t.with_row_inserted(row),
        CommandId::TableColumnAdd => t.with_column_inserted(col),
        CommandId::TableRowRemove => {
            let at = cell.map_or(last(t.row_count()), |c| c.row);
            t.with_row_removed(at)
        }
        CommandId::TableColumnRemove => {
            let at = cell.map_or(last(t.cols()), |c| c.col);
            t.with_column_removed(at)
        }
        _ => t,
    };
    let moved = cell.map(|c| TableCell {
        row: c.row.min(last(next.row_count())),
        col: c.col.min(last(next.cols())),
        ..c
    });
    (next, moved)
}

/// Open the master of the page in view; a page with none gets a new one first.
fn edit_master(state: &mut AppState) {
    let page = state.page.0.saturating_sub(1);
    let Some(sheet) = state.active.map(|i| &mut state.sheets[i]) else {
        return;
    };
    if let Some(id) = sheet.doc.master_of_page(page).map(|m| m.id) {
        sheet.enter_master(id);
        return;
    }
    let name = format!("Master {}", sheet.doc.masters().len() + 1);
    let Ok((edit, id)) = sheet.doc.add_master_edit(&name) else {
        return;
    };
    sheet.seal();
    sheet.edit(edit);
    if let Ok(assign) = sheet.doc.assign_master_edit(page, Some(id)) {
        sheet.edit(assign);
    }
    sheet.seal();
    sheet.enter_master(id);
}

/// A new, empty master, opened for editing. No page uses it until one is given it.
fn new_master(state: &mut AppState) {
    let Some(sheet) = state.active.map(|i| &mut state.sheets[i]) else {
        return;
    };
    let name = format!("Master {}", sheet.doc.masters().len() + 1);
    if let Ok((edit, id)) = sheet.doc.add_master_edit(&name) {
        one_step(sheet, edit);
        sheet.enter_master(id);
    }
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
    fn rows_go_in_below_the_cell_being_typed_in_else_at_the_end() {
        let t = table(3, 2).with_cell(1, 0, "x");
        let cell = TableCell {
            id: RegionId(1),
            row: 1,
            col: 0,
        };
        let (next, _) = table_change(&t, CommandId::TableRowAdd, Some(cell));
        assert_eq!(next.rows[1][0], "x");
        assert_eq!(next.rows[2][0], "", "the new row is under the cell");
        let (next, _) = table_change(&t, CommandId::TableRowAdd, None);
        assert_eq!(next.row_count(), 4);
        assert_eq!(next.rows[1][0], "x");
    }

    #[test]
    fn deleting_removes_the_row_being_typed_in_and_keeps_the_cell_inside() {
        let t = table(2, 2).with_cell(1, 1, "x");
        let cell = TableCell {
            id: RegionId(1),
            row: 1,
            col: 1,
        };
        let (next, moved) = table_change(&t, CommandId::TableRowRemove, Some(cell));
        assert_eq!(next.row_count(), 1);
        assert_eq!(moved.map(|c| c.row), Some(0));
        let (next, moved) = table_change(&t, CommandId::TableColumnRemove, Some(cell));
        assert_eq!(next.cols(), 1);
        assert_eq!(moved.map(|c| c.col), Some(0));
    }
}

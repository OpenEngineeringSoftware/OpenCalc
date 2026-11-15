//! The Insert Matrix window: how many rows and columns. It uses buttons rather than
//! typed numbers, so it never takes the keyboard from a region being edited. The
//! sizes live in egui's memory (they are not document state); Insert goes out as a
//! command (rule R4).

use eframe::egui::{self, Context, Id, Ui};

use super::Commands;
use crate::app::inserting::{MAX_CELLS, MAX_SIDE};
use crate::app::AppState;
use crate::commands::CommandId;
use crate::theme::{metrics, Theme};
use crate::widgets;

pub fn show(ctx: &Context, state: &AppState, out: &mut Commands) {
    if !state.matrix_open {
        return;
    }
    if state.active.is_none() {
        out.push(CommandId::MatrixClose);
        return;
    }
    let id = Id::new("matrix-size");
    let (mut rows, mut cols) = ctx.data(|d| d.get_temp::<(u8, u8)>(id)).unwrap_or((2, 2));
    let mut open = true;
    let theme = &state.theme;
    widgets::dialog(ctx, theme, "Insert Matrix", &mut open, 260.0, |ui| {
        let (r, c) = (rows, cols);
        stepper(ui, theme, "Rows", &mut rows, |n| n * c <= MAX_CELLS);
        stepper(ui, theme, "Columns", &mut cols, |n| r * n <= MAX_CELLS);
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if widgets::primary_button(ui, theme, "Insert").clicked() {
                out.push(CommandId::InsertMatrixSize(rows, cols));
            }
            if widgets::secondary_button(ui, theme, "Cancel").clicked() {
                out.push(CommandId::MatrixClose);
            }
        });
    });
    ctx.data_mut(|d| d.insert_temp(id, (rows, cols)));
    if !open {
        out.push(CommandId::MatrixClose);
    }
}

/// A number with minus and plus buttons; plus stops where `allowed` says no.
fn stepper(ui: &mut Ui, theme: &Theme, label: &str, value: &mut u8, allowed: impl Fn(u8) -> bool) {
    let side = egui::Vec2::splat(metrics::CONTROL_HEIGHT);
    widgets::property_row(ui, theme, label, |ui| {
        if ui
            .add(egui::Button::new("\u{2212}").min_size(side))
            .clicked()
        {
            *value = value.saturating_sub(1).max(1);
        }
        ui.add_sized(
            [32.0, metrics::CONTROL_HEIGHT],
            egui::Label::new(value.to_string()),
        );
        let more = ui.add_enabled(
            *value < MAX_SIDE && allowed(*value + 1),
            egui::Button::new("+").min_size(side),
        );
        if more.clicked() {
            *value += 1;
        }
    });
}

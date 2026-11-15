//! The About window.

use eframe::egui::{Context, RichText};

use super::Commands;
use crate::app::AppState;
use crate::commands::CommandId;
use crate::theme::type_size;
use crate::widgets;

pub fn show(ctx: &Context, state: &AppState, out: &mut Commands) {
    if !state.about_open {
        return;
    }
    let mut open = true;
    let theme = &state.theme;
    widgets::dialog(ctx, theme, "About OpenCalc", &mut open, 380.0, |ui| {
        ui.horizontal(|ui| {
            ui.add(crate::logo::image(ctx, 56.0));
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("OpenCalc {}", opencalc_core::version()))
                        .size(type_size::HEADING),
                );
                ui.label(
                    RichText::new("An original engineering worksheet written in Rust.")
                        .color(theme.text_weak),
                );
                ui.label(RichText::new("GPL-3.0-or-later.").color(theme.text_weak));
            });
        });
        ui.add_space(12.0);
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if widgets::primary_button(ui, theme, "OK").clicked() {
                    out.push(CommandId::HelpAboutClose);
                }
            },
        );
    });
    if !open {
        out.push(CommandId::HelpAboutClose);
    }
}

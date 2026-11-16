//! The strip above the page while a page master is edited, so it is plain the page in front
//! of you is not the document. The master's settings are on the ribbon's Master tab.

use eframe::egui::{self, RichText, Ui};
use opencalc_core::document::MasterId;

use crate::app::AppState;
use crate::theme::type_size;

/// The strip above the page while a master is edited, so the person always knows the page
/// in front of them is not the document. True when Done is clicked.
pub fn banner(ui: &mut Ui, state: &AppState, sheet: usize, id: MasterId) -> bool {
    let theme = state.theme;
    let name = state.sheets[sheet]
        .doc
        .master(id)
        .map_or("", |m| m.name.as_str());
    let mut done = false;
    egui::Frame::new()
        .fill(theme.accent)
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Editing master \"{name}\": what you place here shows behind every page that uses it."))
                        .color(theme.text_on_accent)
                        .size(type_size::BODY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    done = ui.button("Close master").clicked();
                });
            });
        });
    done
}

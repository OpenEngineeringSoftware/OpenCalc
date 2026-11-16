//! The page masters in the Pages tab: which master the page in view uses, and the list of
//! masters with New, rename, Edit and Delete. Every change is an ordinary edit, so it undoes.

use eframe::egui::{self, Id, RichText, TextEdit, Ui};
use opencalc_core::document::MasterId;

use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::theme::type_size;
use crate::widgets;

const NONE: &str = "None";

fn small(ui: &mut Ui, state: &AppState, text: &str) {
    ui.label(
        RichText::new(text)
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
}

/// The master of page `page` (from 0), and the list of masters.
pub fn choice(ui: &mut Ui, state: &AppState, page: usize, out: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let doc = &sheet.doc;
    small(ui, state, &format!("Master for page {}", page + 1));
    let current = doc.master_of_page(page).map(|m| m.id);
    let shown = current
        .and_then(|id| doc.master(id))
        .map_or(NONE, |m| m.name.as_str());
    let mut picked: Option<Option<MasterId>> = None;
    widgets::dropdown(
        ui,
        &state.theme,
        "page-master",
        shown,
        ui.available_width(),
        |ui| {
            if ui.selectable_label(current.is_none(), NONE).clicked() {
                picked = Some(None);
            }
            for m in doc.masters() {
                if ui
                    .selectable_label(current == Some(m.id), &m.name)
                    .clicked()
                {
                    picked = Some(Some(m.id));
                }
            }
        },
    );
    if let Some(choice) = picked {
        if let Ok(edit) = doc.assign_master_edit(page, choice) {
            out.push(CanvasCmd::Edit(edit));
            out.push(CanvasCmd::Seal);
        }
    }
    if ui
        .small_button("Use for all pages")
        .on_hover_text("Every page, including pages added later, uses this master")
        .clicked()
    {
        if let Ok(edit) = doc.assign_master_to_all_edit(current) {
            out.push(CanvasCmd::Edit(edit));
            out.push(CanvasCmd::Seal);
        }
    }
    ui.add_space(8.0);
    list(ui, state, out);
}

/// The masters, each with its name to change and buttons to edit or delete it.
fn list(ui: &mut Ui, state: &AppState, out: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let doc = &sheet.doc;
    small(ui, state, "Masters");
    for m in doc.masters() {
        ui.horizontal(|ui| {
            let id = Id::new(("master-name", m.id.0));
            let mut name: String = ui
                .data_mut(|d| d.get_temp(id))
                .unwrap_or_else(|| m.name.clone());
            let field = ui.add(
                TextEdit::singleline(&mut name)
                    .desired_width((ui.available_width() - 120.0).max(40.0)),
            );
            if field.changed() {
                ui.data_mut(|d| d.insert_temp(id, name.clone()));
            }
            if field.lost_focus() {
                if name.trim() != m.name {
                    if let Ok(edit) = doc.rename_master_edit(m.id, &name) {
                        out.push(CanvasCmd::Edit(edit));
                        out.push(CanvasCmd::Seal);
                    }
                }
                ui.data_mut(|d| d.remove::<String>(id));
            }
            if ui
                .small_button("Edit")
                .on_hover_text("Edit this master on its own page")
                .clicked()
            {
                out.push(CanvasCmd::OpenMaster(m.id));
            }
            if ui
                .small_button("Delete")
                .on_hover_text(
                    "Delete this master. Pages that use it use none. Undo brings it back.",
                )
                .clicked()
            {
                if let Ok(edit) = doc.remove_master_edit(m.id) {
                    out.push(CanvasCmd::Edit(edit));
                    out.push(CanvasCmd::Seal);
                }
            }
        });
    }
    if doc.masters().is_empty() {
        small(ui, state, "A master holds what repeats from page to page: a banner, a title block, a page number.");
    }
    if ui.button("New master").clicked() {
        let name = format!("Master {}", doc.masters().len() + 1);
        if let Ok((edit, id)) = doc.add_master_edit(&name) {
            out.push(CanvasCmd::Edit(edit));
            out.push(CanvasCmd::Seal);
            out.push(CanvasCmd::OpenMaster(id));
        }
    }
}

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
                    done = ui.button("Done").clicked();
                });
            });
        });
    done
}

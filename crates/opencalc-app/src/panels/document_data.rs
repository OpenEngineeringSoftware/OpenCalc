//! The Document data window: the named text that describes the document (project number,
//! revision, who checked it). Each piece is a labelled box; whatever is typed shows wherever
//! text says `{name}`, such as the banner and footer of a page master, and in data boxes.
//! Opened from Worksheet > Document data, and from a data box's tab. Every change is an
//! edit, so it undoes; typing in one box is one undo step.

use eframe::egui::{self, Context, Id, RichText, TextEdit, Ui};
use opencalc_core::document::{title_block, Property, MAX_PROPERTIES, MAX_PROPERTY_CHARS};
use opencalc_core::edit::Edit;

use super::Commands;
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::theme::type_size;
use crate::widgets;

/// The window, while it is open.
pub fn show(ctx: &Context, state: &AppState, cmds: &mut Commands, out: &mut Vec<CanvasCmd>) {
    if !state.document_data_open || state.active_sheet().is_none() {
        return;
    }
    let mut open = true;
    widgets::dialog(ctx, &state.theme, "Document data", &mut open, 380.0, |ui| {
        egui::ScrollArea::vertical()
            .max_height(ctx.screen_rect().height() * 0.6)
            .show(ui, |ui| section(ui, state, out));
    });
    if !open {
        cmds.push(CommandId::DocumentDataClose);
    }
}

fn small(ui: &mut Ui, state: &AppState, text: &str) {
    ui.label(
        RichText::new(text)
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
}

fn set(out: &mut Vec<CanvasCmd>, list: Vec<Property>, seal: bool) {
    out.push(CanvasCmd::Edit(Edit::SetProperties(list)));
    if seal {
        out.push(CanvasCmd::Seal);
    }
}

/// The form, for the worksheet in view.
fn section(ui: &mut Ui, state: &AppState, out: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let list = sheet.doc.properties();
    if list.is_empty() {
        small(
            ui,
            state,
            "Project number, revision, who checked it: type each once here and show it anywhere with {name}, such as in a page master or a data box.",
        );
        if ui.button("Add the title block").clicked() {
            set(out, title_block(), true);
        }
    }
    let mut delete = None;
    let box_width = (ui.available_width() - 40.0).max(60.0);
    for (n, p) in list.iter().enumerate() {
        small(ui, state, &format!("{}   {{{}}}", p.label(), p.name));
        ui.horizontal(|ui| {
            let mut value = p.value.clone();
            let field = ui.add(
                TextEdit::singleline(&mut value)
                    .char_limit(MAX_PROPERTY_CHARS)
                    .desired_width(box_width),
            );
            if field.changed() {
                let mut next = list.to_vec();
                next[n].value = value;
                set(out, next, false);
            }
            if field.lost_focus() {
                out.push(CanvasCmd::Seal);
            }
            if ui
                .small_button("×")
                .on_hover_text("Remove this piece of data")
                .clicked()
            {
                delete = Some(n);
            }
        });
    }
    if let Some(n) = delete {
        let mut next = list.to_vec();
        next.remove(n);
        set(out, next, true);
    }
    add_row(ui, state, list, out);
}

/// Add a standard field not there yet, or one of your own name.
fn add_row(ui: &mut Ui, state: &AppState, list: &[Property], out: &mut Vec<CanvasCmd>) {
    if list.len() >= MAX_PROPERTIES {
        return;
    }
    ui.add_space(4.0);
    let have = |name: &str| list.iter().any(|p| p.name == name);
    let missing: Vec<Property> = title_block()
        .into_iter()
        .filter(|p| !have(&p.name))
        .collect();
    if !missing.is_empty() && !list.is_empty() {
        let mut chosen = None;
        egui::ComboBox::from_id_salt("document-data-add")
            .selected_text("Add a standard field...")
            .show_ui(ui, |ui| {
                for p in &missing {
                    if ui.selectable_label(false, p.label()).clicked() {
                        chosen = Some(p.clone());
                    }
                }
            });
        if let Some(p) = chosen {
            let mut next = list.to_vec();
            next.push(p);
            set(out, next, true);
        }
    }
    let id = Id::new("document-data-new-name");
    let mut name: String = ui.data_mut(|d| d.get_temp(id)).unwrap_or_default();
    ui.horizontal(|ui| {
        let field = ui.add(
            TextEdit::singleline(&mut name)
                .hint_text("Your own name, e.g. site")
                .desired_width((ui.available_width() - 48.0).max(60.0)),
        );
        let wanted = name.trim().to_owned();
        let usable = !wanted.is_empty()
            && opencalc_core::document::property_problem(
                &[list, &[Property::new(&wanted, "")]].concat(),
            )
            .is_none();
        let pressed = ui.add_enabled(usable, egui::Button::new("Add")).clicked()
            || (usable && field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
        if pressed {
            let mut next = list.to_vec();
            next.push(Property::new(&wanted, ""));
            set(out, next, true);
            name.clear();
        }
    });
    ui.data_mut(|d| d.insert_temp(id, name));
    small(
        ui,
        state,
        "A name is letters, digits and underscores. Page, pages and title are already taken.",
    );
}

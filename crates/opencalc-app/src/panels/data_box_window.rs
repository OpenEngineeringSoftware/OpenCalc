//! The Element tab of a data box: which piece of document data it shows and edits, its label,
//! and how its value looks. Everything is an edit, so it undoes.

use eframe::egui::{self, Id, RichText, TextEdit, Ui};
use opencalc_core::document::{
    DataBoxSpec, Property, RegionId, RegionKind, LABEL_WIDTH_RANGE, MAX_DATA_LABEL_CHARS,
    MAX_PROPERTY_CHARS,
};
use opencalc_core::edit::Edit;

use super::text_window::{align_control, wrap_controls};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::theme::type_size;
use crate::widgets;

/// The single selected data box, if that is what is selected.
pub fn selected(state: &AppState) -> Option<(RegionId, &DataBoxSpec)> {
    let sheet = state.active_sheet()?;
    let [id] = sheet.canvas.selection.as_slice() else {
        return None;
    };
    match &sheet.doc.region(*id)?.kind {
        RegionKind::DataBox(spec) => Some((*id, spec)),
        _ => None,
    }
}

fn small(ui: &mut Ui, state: &AppState, text: &str) {
    ui.label(
        RichText::new(text)
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
}

fn send(out: &mut Vec<CanvasCmd>, id: RegionId, spec: DataBoxSpec, seal: bool) {
    out.push(CanvasCmd::Edit(Edit::SetDataBox {
        id,
        spec: Box::new(spec),
    }));
    if seal {
        out.push(CanvasCmd::Seal);
    }
}

pub fn body(ui: &mut Ui, state: &AppState, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected(state) else {
        return;
    };
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    small(
        ui,
        state,
        "A data box shows one piece of the document data and is where you type it. Anything that shows {name} follows.",
    );
    ui.add_space(6.0);
    small(ui, state, "Data");
    name_control(ui, state, id, spec, sheet.doc.properties(), out);
    ui.add_space(4.0);
    value_control(ui, state, spec, sheet.doc.properties(), out);
    ui.add_space(8.0);
    small(ui, state, "Label");
    let mut label = spec.label.clone();
    let field = ui.add(
        TextEdit::singleline(&mut label)
            .char_limit(MAX_DATA_LABEL_CHARS)
            .hint_text("Beside the box")
            .desired_width(ui.available_width()),
    );
    if field.changed() {
        send(
            out,
            id,
            DataBoxSpec {
                label,
                ..spec.clone()
            },
            false,
        );
    }
    if field.lost_focus() {
        out.push(CanvasCmd::Seal);
    }
    ui.add_space(4.0);
    small(ui, state, "Label width");
    let mut width = spec.label_width;
    let drag = egui::DragValue::new(&mut width)
        .range(LABEL_WIDTH_RANGE.0..=LABEL_WIDTH_RANGE.1)
        .speed(1.0)
        .max_decimals(0);
    let r = widgets::number_field(ui, &state.theme, drag, "px");
    if r.changed() {
        send(
            out,
            id,
            DataBoxSpec {
                label_width: width,
                ..spec.clone()
            },
            !r.dragged(),
        );
    }
    ui.add_space(8.0);
    align_control(ui, state, id, out);
    ui.add_space(4.0);
    wrap_controls(ui, state, id, out);
    ui.add_space(4.0);
    super::text_height::controls(ui, state, id, out);
}

/// Which data the box is connected to: one that exists, or a new name.
fn name_control(
    ui: &mut Ui,
    state: &AppState,
    id: RegionId,
    spec: &DataBoxSpec,
    list: &[Property],
    out: &mut Vec<CanvasCmd>,
) {
    let shown = if spec.name.is_empty() {
        "Not connected"
    } else {
        spec.name.as_str()
    };
    let mut chosen = None;
    widgets::dropdown(
        ui,
        &state.theme,
        "data-box-name",
        shown,
        ui.available_width(),
        |ui| {
            for p in list {
                if ui
                    .selectable_label(
                        p.name == spec.name,
                        format!("{}   {{{}}}", p.label(), p.name),
                    )
                    .clicked()
                {
                    chosen = Some(p.name.clone());
                }
            }
            if list.is_empty() {
                ui.label("No document data yet: give this box a new name below.");
            }
        },
    );
    if let Some(name) = chosen {
        send(
            out,
            id,
            DataBoxSpec {
                name,
                ..spec.clone()
            },
            true,
        );
    }
    // or a new name, which the box makes when something is typed in it
    let temp = Id::new(("data-box-new-name", id.0));
    let mut name: String = ui.data_mut(|d| d.get_temp(temp)).unwrap_or_default();
    let field = ui.add(
        TextEdit::singleline(&mut name)
            .hint_text("Or a new name, e.g. site")
            .desired_width(ui.available_width()),
    );
    let wanted = name.trim().to_owned();
    let usable = !wanted.is_empty() && DataBoxSpec::name_is_usable(&wanted);
    if !wanted.is_empty() && !usable {
        small(
            ui,
            state,
            "A name is letters, digits and underscores. Page, pages and title are taken.",
        );
    }
    if field.changed() {
        ui.data_mut(|d| d.insert_temp(temp, name));
    }
    if usable && field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        send(
            out,
            id,
            DataBoxSpec {
                name: wanted,
                ..spec.clone()
            },
            true,
        );
        ui.data_mut(|d| d.remove::<String>(temp));
    }
}

/// The value of the connected data, typed here as well as on the page.
fn value_control(
    ui: &mut Ui,
    state: &AppState,
    spec: &DataBoxSpec,
    list: &[Property],
    out: &mut Vec<CanvasCmd>,
) {
    if spec.name.is_empty() {
        return;
    }
    small(ui, state, "Value");
    let mut value = list
        .iter()
        .find(|p| p.name == spec.name)
        .map_or_else(String::new, |p| p.value.clone());
    let field = ui.add(
        TextEdit::singleline(&mut value)
            .char_limit(MAX_PROPERTY_CHARS)
            .desired_width(ui.available_width()),
    );
    if field.changed() {
        let mut next = list.to_vec();
        match next.iter_mut().find(|p| p.name == spec.name) {
            Some(p) => p.value = value,
            None => next.push(Property::new(&spec.name, &value)),
        }
        out.push(CanvasCmd::Edit(Edit::SetProperties(next)));
    }
    if field.lost_focus() {
        out.push(CanvasCmd::Seal);
    }
}

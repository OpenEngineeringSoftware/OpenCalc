//! The Data box tab's Data and Label groups: which piece of the document data the box shows
//! (and is where you type it), its value, and the label beside it. Making a new piece of
//! data is the Document data window's job, so there is one place that names them.

use eframe::egui::{self, Ui};
use opencalc_core::document::{
    DataBoxSpec, Property, RegionId, RegionKind, LABEL_WIDTH_RANGE, MAX_DATA_LABEL_CHARS,
    MAX_PROPERTY_CHARS,
};
use opencalc_core::edit::Edit;

use super::{kit, single};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::theme::Theme;

const LABEL_W: f32 = 46.0;

/// The single selected data box, if that is what is selected.
pub fn selected(state: &AppState) -> Option<(RegionId, &DataBoxSpec)> {
    single(state, |k| match k {
        RegionKind::DataBox(spec) => Some(&**spec),
        _ => None,
    })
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

/// Which data the box shows, its value, and the way to the Document data window.
pub fn data(
    ui: &mut Ui,
    state: &AppState,
    theme: &Theme,
    cmds: &mut Vec<CommandId>,
    out: &mut Vec<CanvasCmd>,
) {
    let Some((id, spec)) = selected(state) else {
        return;
    };
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let list = sheet.doc.properties();
    let shown = if spec.name.is_empty() {
        "Not connected".to_owned()
    } else {
        format!("{{{}}}", spec.name)
    };
    let mut chosen = None;
    kit::labelled(ui, theme, "Shows", LABEL_W, |ui| {
        kit::dropdown(ui, theme, ("data-box-name", id.0), &shown, |ui| {
            for p in list {
                let on = p.name == spec.name;
                if ui
                    .selectable_label(on, format!("{}   {{{}}}", p.label(), p.name))
                    .clicked()
                {
                    chosen = Some(p.name.clone());
                }
            }
            if list.is_empty() {
                ui.label("No document data yet: add some with Document data.");
            }
        });
    });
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
    kit::labelled(ui, theme, "Value", LABEL_W, |ui| {
        value(ui, theme, id, spec, list, out);
    });
    kit::row(ui, |ui| {
        ui.add_space(LABEL_W + 4.0);
        let tip = "Name, add and fill in the document data";
        let icon = CommandId::DocumentData.icon();
        if kit::button(ui, theme, icon, "Document data...", true, tip).clicked() {
            cmds.push(CommandId::DocumentData);
        }
    });
}

/// The value of the connected data, typed here as well as on the page.
fn value(
    ui: &mut Ui,
    theme: &Theme,
    id: RegionId,
    spec: &DataBoxSpec,
    list: &[Property],
    out: &mut Vec<CanvasCmd>,
) {
    let enabled = !spec.name.is_empty();
    let mut value = list
        .iter()
        .find(|p| p.name == spec.name)
        .map_or_else(String::new, |p| p.value.clone());
    let r = ui
        .add_enabled_ui(enabled, |ui| {
            kit::field(
                ui,
                theme,
                ("data-box-value", id.0),
                &mut value,
                "",
                MAX_PROPERTY_CHARS,
            )
        })
        .inner;
    if r.changed() && enabled {
        let mut next = list.to_vec();
        match next.iter_mut().find(|p| p.name == spec.name) {
            Some(p) => p.value = value,
            None => next.push(Property::new(&spec.name, &value)),
        }
        out.push(CanvasCmd::Edit(Edit::SetProperties(next)));
    }
    if r.lost_focus() {
        out.push(CanvasCmd::Seal);
    }
}

/// The label beside the box, and how wide its column is.
pub fn label(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected(state) else {
        return;
    };
    kit::labelled(ui, theme, "Label", LABEL_W, |ui| {
        let mut label = spec.label.clone();
        let salt = ("data-box-label", id.0);
        let r = kit::field(
            ui,
            theme,
            salt,
            &mut label,
            "beside the box",
            MAX_DATA_LABEL_CHARS,
        );
        if r.changed() {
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
        if r.lost_focus() {
            out.push(CanvasCmd::Seal);
        }
    });
    kit::labelled(ui, theme, "Width", LABEL_W, |ui| {
        let mut width = spec.label_width;
        let drag = egui::DragValue::new(&mut width)
            .range(LABEL_WIDTH_RANGE.0..=LABEL_WIDTH_RANGE.1)
            .speed(1.0)
            .max_decimals(0);
        let r = kit::number(ui, theme, drag, "px", 80.0).on_hover_text("Width of the label column");
        if r.changed() {
            let next = DataBoxSpec {
                label_width: width,
                ..spec.clone()
            };
            send(out, id, next, !r.dragged());
        }
    });
}

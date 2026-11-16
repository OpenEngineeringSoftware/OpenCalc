//! The text panel: appears in the Properties side panel while
//! one text region is selected. It holds bold, italic, underline and the text
//! colours. They act on the characters marked in the editor (remembered after a
//! click moves the focus here) or, with none marked, on the whole text.

use eframe::egui::{self, Color32, RichText, Sense, Stroke, Ui, Vec2};
use opencalc_core::document::RegionId;
use opencalc_core::document::{RunStyle, TEXT_COLOURS};
use opencalc_core::edit::Edit;

use crate::app::formatting::text_target;
use crate::app::AppState;
use crate::canvas::text_style::COLOURS;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::theme::type_size;
use crate::widgets;

use super::colour_picker;

/// The sizes offered, in points. Any other size in a file is kept and shown as it is.
const SIZES: [u8; 15] = [8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 32, 36, 48, 72];

/// Whether a text region is selected, so there are text settings to show.
pub fn wanted(state: &AppState) -> bool {
    text_target(state).is_some()
}

/// The text settings of the selected text region.
pub fn body(ui: &mut Ui, state: &AppState, cmds: &mut Vec<CommandId>, out: &mut Vec<CanvasCmd>) {
    let Some(target) = text_target(state) else {
        return;
    };
    let on = crate::app::formatting::style_commands(state);
    ui.label(
        RichText::new(if target.marked {
            "Applies to the marked characters"
        } else {
            "Applies to all the text"
        })
        .size(type_size::SMALL)
        .color(state.theme.text_weak),
    );
    ui.horizontal(|ui| {
        for (command, label) in [
            (CommandId::FormatBold, "B"),
            (CommandId::FormatItalic, "I"),
            (CommandId::FormatUnderline, "U"),
        ] {
            let text = match command {
                CommandId::FormatBold => RichText::new(label).strong(),
                CommandId::FormatItalic => RichText::new(label).italics(),
                _ => RichText::new(label).underline(),
            };
            if ui
                .add(
                    egui::Button::new(text)
                        .selected(on.contains(&command))
                        .min_size(Vec2::splat(crate::theme::metrics::CONTROL_HEIGHT)),
                )
                .clicked()
            {
                cmds.push(command);
            }
        }
    });
    ui.add_space(4.0);
    size_control(ui, state, &target, out);
    ui.add_space(4.0);
    ui.label(
        RichText::new("Colour")
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
    ui.horizontal_wrapped(|ui| {
        let mut choose = |colour: Option<u8>| {
            out.push(CanvasCmd::Edit(Edit::SetRuns {
                id: target.id,
                runs: target.restyled(|s: &mut RunStyle| s.colour = colour),
            }));
            out.push(CanvasCmd::Seal);
        };
        if widgets::secondary_button(ui, &state.theme, "Default").clicked() {
            choose(None);
        }
        for k in 0..TEXT_COLOURS {
            let (name, colour) = COLOURS[usize::from(k)];
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
            ui.painter().rect_filled(rect, 3.0, colour);
            ui.painter().rect_stroke(
                rect,
                3.0,
                Stroke::new(1.0_f32, Color32::from_black_alpha(80)),
                egui::StrokeKind::Inside,
            );
            if response.on_hover_text(name).clicked() {
                choose(Some(k));
            }
        }
    });
    ui.add_space(4.0);
    fill_control(ui, state, target.id, out);
}

fn small_label(ui: &mut Ui, state: &AppState, text: &str) {
    ui.label(
        RichText::new(text)
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
}

/// The size of the marked characters (or all the text): a size in points, the
/// default, or "Mixed" when the characters differ.
fn size_control(
    ui: &mut Ui,
    state: &AppState,
    target: &crate::app::formatting::TextTarget,
    out: &mut Vec<CanvasCmd>,
) {
    small_label(ui, state, "Size");
    let uniform = |size: Option<u8>| target.all_have(|s: &RunStyle| s.size == size);
    let label = if target.chars == 0 || uniform(None) {
        "Default".to_owned()
    } else {
        let known = (6..=96).find(|pt| uniform(Some(*pt)));
        known.map_or("Mixed".to_owned(), |pt| format!("{pt} pt"))
    };
    let mut chosen = None;
    widgets::dropdown(
        ui,
        &state.theme,
        "text-size",
        &label,
        ui.available_width(),
        |ui| {
            if ui.selectable_label(uniform(None), "Default").clicked() {
                chosen = Some(None);
            }
            for pt in SIZES {
                if ui
                    .selectable_label(uniform(Some(pt)), format!("{pt} pt"))
                    .clicked()
                {
                    chosen = Some(Some(pt));
                }
            }
        },
    );
    if let Some(size) = chosen {
        out.push(CanvasCmd::Edit(Edit::SetRuns {
            id: target.id,
            runs: target.restyled(|s: &mut RunStyle| s.size = size),
        }));
        out.push(CanvasCmd::Seal);
    }
}

/// The colour behind the whole text block (a banner or a heading bar).
fn fill_control(ui: &mut Ui, state: &AppState, id: RegionId, out: &mut Vec<CanvasCmd>) {
    let Some(region) = state.active_sheet().and_then(|s| s.doc.region(id)) else {
        return;
    };
    small_label(ui, state, "Fill");
    let auto = state.theme.surface.to_srgba_unmultiplied();
    let picked = colour_picker::button(
        ui,
        egui::Id::new(("text-fill", id.0)),
        region.fill,
        auto,
        "No fill",
        &state.theme,
    );
    if let Some(p) = picked {
        out.push(CanvasCmd::Edit(Edit::SetFill { id, fill: p.colour }));
        if p.done {
            out.push(CanvasCmd::Seal);
        }
    }
}

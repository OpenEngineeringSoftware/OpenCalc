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
    align_control(ui, state, target.id, out);
    ui.add_space(4.0);
    wrap_controls(ui, state, target.id, out);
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
    ui.add_space(4.0);
    value_control(ui, state, target.id, out);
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

/// Insert a calculated value into the text: `{name}`, replaced by the variable's current
/// value wherever the text is shown or printed. It goes where the caret was in this text
/// (in place of what was selected), or at the end when the text was not being edited.
fn value_control(ui: &mut Ui, state: &AppState, id: RegionId, out: &mut Vec<CanvasCmd>) {
    small_label(ui, state, "Insert value");
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let mut names: Vec<&String> = state.output.defined.keys().collect();
    names.sort();
    let units = sheet.doc.unit_system();
    let defaults = crate::app::formatting::defaults(state);
    let mut chosen = None;
    widgets::dropdown(
        ui,
        &state.theme,
        "text-value",
        "Choose a value...",
        ui.available_width(),
        |ui| {
            // Document data first, then the page, then what the calculation defines.
            for p in sheet.doc.properties() {
                let shown = if p.value.is_empty() {
                    "(empty)"
                } else {
                    &p.value
                };
                if ui
                    .selectable_label(false, format!("{}   {shown}", p.name))
                    .clicked()
                {
                    chosen = Some(p.name.clone());
                }
            }
            for builtin in opencalc_core::document::BUILTIN_FIELDS {
                if ui.selectable_label(false, builtin).clicked() {
                    chosen = Some(builtin.to_owned());
                }
            }
            if names.is_empty() {
                ui.label("Values you define with := are listed here.");
            }
            for name in names {
                let shown = match state.output.values.get(&state.output.defined[name]) {
                    Some(Ok(v)) => crate::format::format_value_with(v, units, &defaults),
                    _ => "error".to_owned(),
                };
                if ui
                    .selectable_label(false, format!("{name}   {shown}"))
                    .clicked()
                {
                    chosen = Some(name.clone());
                }
            }
        },
    );
    small_label(
        ui,
        state,
        "Written {name}. {name:2} sets the decimals and {name:kW} the unit.",
    );
    if let Some(name) = chosen {
        insert_value(sheet, id, &name, out);
    }
}

fn insert_value(
    sheet: &crate::sheet::OpenSheet,
    id: RegionId,
    name: &str,
    out: &mut Vec<CanvasCmd>,
) {
    let Some(opencalc_core::document::RegionKind::Text { text }) =
        sheet.doc.region(id).map(|r| r.kind.clone())
    else {
        return;
    };
    let chars: Vec<char> = text.chars().collect();
    let caret = sheet
        .canvas
        .text_caret
        .filter(|(who, _)| *who == id)
        .map_or(chars.len(), |(_, at)| at.min(chars.len()));
    // What was marked is replaced, as typing over it would.
    let (from, to) = sheet
        .canvas
        .text_sel
        .filter(|(who, a, b)| *who == id && *b <= chars.len() && (*a..=*b).contains(&caret))
        .map_or((caret, caret), |(_, a, b)| (a, b));
    let field = format!("{{{name}}}");
    let mut next: String = chars[..from].iter().collect();
    next.push_str(&field);
    next.extend(&chars[to..]);
    if next.chars().count() > opencalc_core::persist::MAX_TEXT_CHARS {
        return;
    }
    out.push(CanvasCmd::Edit(Edit::SetText { id, text: next }));
    out.push(CanvasCmd::Seal);
    // The next insertion goes after this one.
    out.push(CanvasCmd::TextCaret(id, from + field.chars().count()));
}

/// Wrap on or off, and what a line that is too long does when it is off.
pub(super) fn wrap_controls(ui: &mut Ui, state: &AppState, id: RegionId, out: &mut Vec<CanvasCmd>) {
    let Some(region) = state.active_sheet().and_then(|s| s.doc.region(id)) else {
        return;
    };
    let style = region.style;
    let mut send = |next: opencalc_core::document::FontStyle| {
        out.push(CanvasCmd::Edit(Edit::SetFontStyle { id, style: next }));
        out.push(CanvasCmd::Seal);
    };
    let mut wrap = style.wrap;
    if ui
        .checkbox(&mut wrap, "Wrap text")
        .on_hover_text("Off: one line, cut at the edge of the block")
        .changed()
    {
        send(opencalc_core::document::FontStyle { wrap, ..style });
    }
    small_label(ui, state, "If too long");
    ui.add_enabled_ui(!style.wrap, |ui| {
        ui.horizontal_wrapped(|ui| {
            for overflow in opencalc_core::document::TextOverflow::ALL {
                let on = style.overflow == overflow;
                if ui
                    .add(egui::Button::new(overflow.label()).selected(on))
                    .clicked()
                    && !on
                {
                    send(opencalc_core::document::FontStyle { overflow, ..style });
                }
            }
        });
    });
}

/// Left, centre or right: where the lines of the whole block sit.
pub(super) fn align_control(ui: &mut Ui, state: &AppState, id: RegionId, out: &mut Vec<CanvasCmd>) {
    let Some(region) = state.active_sheet().and_then(|s| s.doc.region(id)) else {
        return;
    };
    small_label(ui, state, "Alignment");
    ui.horizontal(|ui| {
        for align in opencalc_core::document::TextAlign::ALL {
            let on = region.style.align == align;
            if ui
                .add(egui::Button::new(align.label()).selected(on))
                .clicked()
                && !on
            {
                out.push(CanvasCmd::Edit(Edit::SetFontStyle {
                    id,
                    style: opencalc_core::document::FontStyle {
                        align,
                        ..region.style
                    },
                }));
                out.push(CanvasCmd::Seal);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::OpenSheet;
    use opencalc_core::document::{Point, RegionKind, Worksheet};

    fn sheet(text: &str) -> (OpenSheet, RegionId) {
        let mut doc = Worksheet::new("t");
        let r = doc.new_region(RegionKind::Text { text: text.into() }, Point::default());
        let id = r.id;
        doc.apply(Edit::InsertRegions {
            regions: vec![(0, r)],
        })
        .unwrap();
        (OpenSheet::loaded(doc, None), id)
    }

    /// The text the insertion would leave, and where it puts the caret.
    fn inserted(sheet: &OpenSheet, id: RegionId) -> (String, Option<usize>) {
        let mut out = Vec::new();
        insert_value(sheet, id, "Q", &mut out);
        let text = out.iter().find_map(|c| match c {
            CanvasCmd::Edit(Edit::SetText { text, .. }) => Some(text.clone()),
            _ => None,
        });
        let caret = out.iter().find_map(|c| match c {
            CanvasCmd::TextCaret(_, at) => Some(*at),
            _ => None,
        });
        (text.unwrap_or_default(), caret)
    }

    #[test]
    fn a_value_goes_at_the_end_when_the_text_was_not_being_edited() {
        let (s, id) = sheet("Heat: ");
        assert_eq!(inserted(&s, id), ("Heat: {Q}".into(), Some(9)));
    }

    #[test]
    fn a_value_goes_where_the_caret_was() {
        let (mut s, id) = sheet("Heat kW.");
        s.canvas.text_caret = Some((id, 5));
        assert_eq!(inserted(&s, id), ("Heat {Q}kW.".into(), Some(8)));
    }

    #[test]
    fn a_value_replaces_what_was_marked() {
        let (mut s, id) = sheet("Heat XXX kW.");
        s.canvas.text_caret = Some((id, 5));
        s.canvas.text_sel = Some((id, 5, 8));
        assert_eq!(inserted(&s, id).0, "Heat {Q} kW.");
    }

    #[test]
    fn a_caret_left_in_another_block_is_ignored() {
        let (mut s, id) = sheet("ab");
        s.canvas.text_caret = Some((RegionId(99), 1));
        assert_eq!(inserted(&s, id).0, "ab{Q}");
    }
}

//! The Text tab's Font and Insert groups. They act on the characters marked in the editor
//! (remembered after a click moves the focus to the ribbon) or, with none marked, on the
//! whole text.

use eframe::egui::{self, Ui};
use opencalc_core::document::{Colour, RegionId, RunStyle};
use opencalc_core::edit::Edit;

use super::kit;
use crate::app::formatting::{style_commands, text_target, TextTarget};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::icons;
use crate::theme::Theme;

/// The sizes offered, in points. Any other size in a file is kept and shown as it is.
const SIZES: [u8; 15] = [8, 9, 10, 11, 12, 14, 16, 18, 20, 24, 28, 32, 36, 48, 72];

/// Size; bold, italic, underline and colour; and what they apply to.
pub fn font(
    ui: &mut Ui,
    state: &AppState,
    theme: &Theme,
    cmds: &mut Vec<CommandId>,
    out: &mut Vec<CanvasCmd>,
) {
    let Some(target) = text_target(state) else {
        return;
    };
    kit::labelled(ui, theme, "Size", 34.0, |ui| size(ui, theme, &target, out));
    let on = style_commands(state);
    kit::row(ui, |ui| {
        for (command, icon) in [
            (CommandId::FormatBold, icons::BOLD),
            (CommandId::FormatItalic, icons::ITALIC),
            (CommandId::FormatUnderline, icons::UNDERLINE),
        ] {
            let tip = command.label();
            if kit::toggle(ui, theme, icon, on.contains(&command), true, tip).clicked() {
                cmds.push(command);
            }
        }
        colour(ui, theme, &target, out);
    });
    let applies = if target.marked {
        "To the marked characters"
    } else {
        "To all the text"
    };
    kit::note(ui, theme, applies);
}

/// The size of the marked characters (or all the text): a size in points, the default, or
/// "Mixed" when the characters differ.
fn size(ui: &mut Ui, theme: &Theme, target: &TextTarget, out: &mut Vec<CanvasCmd>) {
    let uniform = |size: Option<u8>| target.all_have(|s: &RunStyle| s.size == size);
    let label = if target.chars == 0 || uniform(None) {
        "Default".to_owned()
    } else {
        let known = (6..=96).find(|pt| uniform(Some(*pt)));
        known.map_or("Mixed".to_owned(), |pt| format!("{pt} pt"))
    };
    let mut chosen = None;
    kit::dropdown(ui, theme, "text-size", &label, |ui| {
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
    });
    if let Some(size) = chosen {
        out.push(CanvasCmd::Edit(Edit::SetRuns {
            id: target.id,
            runs: target.restyled(|s: &mut RunStyle| s.size = size),
        }));
        out.push(CanvasCmd::Seal);
    }
}

/// The colour of the marked characters (or all the text). "Automatic" is the normal text
/// colour.
fn colour(ui: &mut Ui, theme: &Theme, target: &TextTarget, out: &mut Vec<CanvasCmd>) {
    // Text with no colour of its own is drawn in the page's ink, whatever the window theme.
    let normal = crate::theme::Theme::paper().text.to_array();
    let id = egui::Id::new(("text-colour", target.id.0));
    let width = ui.available_width();
    // No colour of its own is the normal text colour: the well shows it, not "none".
    let current = target.runs_colour().or(Some(Colour::Auto));
    let picked = kit::colour(ui, theme, id, current, normal, "", width);
    if let Some(p) = picked {
        let colour = p.colour.filter(|c| *c != Colour::Auto);
        out.push(CanvasCmd::Edit(Edit::SetRuns {
            id: target.id,
            runs: target.restyled(|s: &mut RunStyle| s.colour = colour),
        }));
        if p.done {
            out.push(CanvasCmd::Seal);
        }
    }
}

/// Insert a calculated value or a piece of document data into the text: `{name}`,
/// replaced by its current value wherever the text is shown or printed.
pub fn value(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some(target) = text_target(state) else {
        return;
    };
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let mut names: Vec<&String> = state.output.defined.keys().collect();
    names.sort();
    let units = sheet.doc.unit_system();
    let defaults = crate::app::formatting::defaults(state);
    let mut chosen = None;
    let tip = "Put a calculated value or document data into the text, as {name}. It shows the \
               value wherever the text is shown or printed. Written {name:2} sets the decimals \
               and {name:kW} the unit.";
    let id = egui::Id::new(("text-value", target.id.0));
    kit::large_menu(ui, theme, id, (icons::FIELD, "Insert value", tip), |ui| {
        {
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
            for name in &names {
                let shown = match state.output.values.get(&state.output.defined[*name]) {
                    Some(Ok(v)) => crate::format::format_value_with(v, units, &defaults),
                    _ => "error".to_owned(),
                };
                if ui
                    .selectable_label(false, format!("{name}   {shown}"))
                    .clicked()
                {
                    chosen = Some((*name).clone());
                }
            }
        }
    });
    if let Some(name) = chosen {
        insert_value(sheet, target.id, &name, out);
    }
}

/// Put `{name}` where the caret was in this text (in place of what was selected), or at the
/// end when the text was not being edited.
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

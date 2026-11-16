//! The right pane: what is wrong with the worksheet, and nothing else
//! (`docs/UI_STRUCTURE.md`). It never holds a setting, so it does not change meaning with
//! the selection. It is closed until asked for: the status bar's problem count, Run checks
//! or View > Problems pane.
//!
//! At the top, the problems of the one selected block (the page only outlines it; the
//! words are here). Under that, every problem in the worksheet: click one to go to it.

use eframe::egui::{self, Context, Frame, RichText};

use super::{check, Commands};
use crate::app::AppState;
use crate::commands::CommandId;
use crate::theme::type_size;
use crate::widgets;

/// Whether the pane is showing now.
pub fn visible(state: &AppState) -> bool {
    state.problems_open && state.active_sheet().is_some()
}

pub fn show(ctx: &Context, state: &AppState, cmds: &mut Commands) {
    if !visible(state) {
        return;
    }
    let theme = state.theme;
    let frame = Frame::new().fill(theme.surface).inner_margin(8);
    egui::SidePanel::right(egui::Id::new(("problems", state.layout_gen)))
        .default_width(280.0)
        .width_range(220.0..=520.0)
        .resizable(true)
        .frame(frame)
        .show(ctx, |ui| {
            // A panel is saved at its frame's width, and a frame shrinks to its
            // content, so claim the full width or the panel collapses.
            ui.set_min_width(ui.available_width());
            let (errors, warnings) = state.problem_counts();
            let title = match errors + warnings {
                0 => "Problems".to_owned(),
                n => format!("Problems {n}"),
            };
            let (_, closed) =
                widgets::tab_strip(ui, &theme, 0, &[title], Some("Close the Problems pane"));
            if closed {
                cmds.push(CommandId::ViewProblems);
            }
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    this_block(ui, state);
                    check::body(ui, state, cmds);
                });
        });
}

/// What is wrong with the one block that is selected, if anything.
fn this_block(ui: &mut egui::Ui, state: &AppState) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let [id] = sheet.canvas.selection.as_slice() else {
        return;
    };
    let said = crate::app::problems::of_block(state, *id);
    if said.is_empty() {
        return;
    }
    let theme = state.theme;
    ui.label(
        RichText::new("THE SELECTED REGION")
            .size(type_size::SMALL)
            .color(theme.text_weak),
    );
    for problem in said {
        check::row(ui, &theme, problem.severity, "", &problem.text, false);
    }
    ui.add_space(8.0);
    ui.label(
        RichText::new("THE WORKSHEET")
            .size(type_size::SMALL)
            .color(theme.text_weak),
    );
}

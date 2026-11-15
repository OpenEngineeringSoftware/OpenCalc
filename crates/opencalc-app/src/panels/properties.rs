//! The Properties panel: a side panel at the right of the page that holds the
//! settings of the selected shape, plot, table, picture or text. It shares the window
//! with the page instead of floating over it, so nothing it shows hides the
//! worksheet, and it can be made wider or narrower.

use eframe::egui::{self, Context, Frame, RichText};

use super::{
    check, document_panel, picture_window, plot_window, shape_controls, table_window, text_window,
    Commands,
};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::theme::type_size;
use opencalc_core::document::RegionId;

/// What the panel is showing settings for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Nothing is selected: the worksheet's own settings.
    Worksheet,
    Shape,
    Plot,
    Table,
    Picture,
    Text,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Kind::Worksheet => "Worksheet",
            Kind::Shape => "Shape",
            Kind::Plot => "Plot",
            Kind::Table => "Table",
            Kind::Picture => "Picture",
            Kind::Text => "Text",
        }
    }
}

/// The settings the current selection calls for, if any.
pub fn wanted(state: &AppState) -> Option<Kind> {
    if shape_controls::selected_shape(state).is_some() {
        Some(Kind::Shape)
    } else if plot_window::selected_plot(state).is_some() {
        Some(Kind::Plot)
    } else if table_window::selected_table(state).is_some() {
        Some(Kind::Table)
    } else if picture_window::selected_picture(state).is_some() {
        Some(Kind::Picture)
    } else if text_window::wanted(state) {
        Some(Kind::Text)
    } else {
        None
    }
}

/// What the selection is, as far as the panel is concerned: the kind of settings and
/// which things they are for. Selecting something else is a new target.
pub type Target = (Kind, Vec<RegionId>);

fn target(state: &AppState) -> Option<Target> {
    let sheet = state.active_sheet()?;
    Some((wanted(state)?, sheet.canvas.selection.clone()))
}

/// Open the panel when the user selects something that has settings, and leave it
/// alone otherwise: a panel the user closed stays closed until they ask for it again
/// (View, or the Page setup button) or select something else with settings.
pub fn sync(state: &mut AppState) {
    let now = target(state);
    if now != state.properties_target {
        if now.is_some() {
            state.properties_open = true;
        }
        state.properties_target = now;
    }
}

/// The settings the panel shows right now: those of the selection, or the worksheet's
/// when nothing with settings is selected. `None` when the panel is closed.
pub fn visible(state: &AppState) -> Option<Kind> {
    if !state.properties_open || state.active_sheet().is_none() {
        return None;
    }
    Some(wanted(state).unwrap_or(Kind::Worksheet))
}

pub fn show(ctx: &Context, state: &AppState, cmds: &mut Commands, out: &mut Vec<CanvasCmd>) {
    let Some(kind) = visible(state) else {
        return;
    };
    let theme = state.theme;
    let frame = Frame::new().fill(theme.surface).inner_margin(8);
    egui::SidePanel::right("properties")
        .default_width(280.0)
        .width_range(240.0..=560.0)
        .resizable(true)
        .frame(frame)
        .show(ctx, |ui| {
            // A panel is saved at its frame's width, and a frame shrinks to its
            // content, so claim the full width or the panel collapses.
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if state.check.open {
                        "PROBLEMS".to_owned()
                    } else {
                        kind.title().to_uppercase()
                    })
                    .size(type_size::SMALL)
                    .color(theme.text_weak),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let close = egui::Button::new(
                        RichText::new(crate::icons::CLOSE.to_string()).size(type_size::BODY),
                    )
                    .frame(false);
                    if ui.add(close).on_hover_text("Close the panel").clicked() {
                        cmds.push(CommandId::ViewProperties);
                    }
                });
            });
            tabs(ui, state, cmds);
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if state.check.open {
                        check::body(ui, state, cmds);
                        return;
                    }
                    problems(ui, state);
                    match kind {
                        Kind::Worksheet => document_panel::body(ui, state, cmds, out),
                        Kind::Shape => shape_controls::body(ui, state, cmds, out),
                        Kind::Plot => plot_window::body(ui, state, out),
                        Kind::Table => table_window::body(ui, state, cmds, out),
                        Kind::Picture => picture_window::body(ui, state, cmds, out),
                        Kind::Text => text_window::body(ui, state, cmds, out),
                    }
                });
        });
}

/// What is wrong with the one block that is selected, if anything: the reasons the page
/// does not give (it only outlines the block). Above the block's own settings.
fn problems(ui: &mut egui::Ui, state: &AppState) {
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
        RichText::new("PROBLEMS")
            .size(type_size::SMALL)
            .color(theme.text_weak),
    );
    for line in said {
        ui.label(
            RichText::new(format!("{}  {line}", crate::icons::WARNING))
                .size(type_size::BODY)
                .color(theme.warning),
        );
    }
    ui.add_space(8.0);
}

/// The two tabs of the panel: the settings of what is selected, and the worksheet's
/// problems.
fn tabs(ui: &mut egui::Ui, state: &AppState, cmds: &mut Commands) {
    let theme = state.theme;
    let (errors, warnings) = state.problem_counts();
    let problems = match errors + warnings {
        0 => "Problems".to_owned(),
        n => format!("Problems {n}"),
    };
    ui.horizontal(|ui| {
        for (title, on, command) in [
            (
                "Settings".to_owned(),
                !state.check.open,
                CommandId::CheckClose,
            ),
            (problems, state.check.open, CommandId::CalcCheck),
        ] {
            let text = RichText::new(title).size(type_size::BODY).color(if on {
                theme.text
            } else {
                theme.text_weak
            });
            let button = egui::Button::new(text)
                .fill(if on {
                    theme.raised
                } else {
                    egui::Color32::TRANSPARENT
                })
                .stroke(egui::Stroke::NONE);
            if ui.add(button).clicked() && !on {
                cmds.push(command);
            }
        }
    });
}

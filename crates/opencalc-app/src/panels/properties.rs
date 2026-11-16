//! The Properties panel: a side panel at the right of the page with three tabs: the
//! settings of the selected block (math, shape, plot, table, picture or text), the
//! worksheet's own settings, and its problems. It shares the window with the page instead
//! of floating over it, so nothing it shows hides the worksheet, and it can be made wider
//! or narrower. Which tab shows is the person's choice: selecting something never opens the
//! panel or switches the tab.

use eframe::egui::{self, Context, Frame, RichText};

use super::{
    check, data_box_window, document_panel, math_panel, picture_window, plot_window,
    shape_controls, table_window, text_window, Commands,
};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::{CommandId, PropertiesTab};
use crate::theme::type_size;
use crate::widgets;

/// What the panel is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The worksheet's own settings.
    Worksheet,
    /// The worksheet's problems.
    Problems,
    /// The block tab with no block to show: nothing is selected, or what is has no settings
    /// in common.
    Nothing,
    Math,
    Shape,
    Plot,
    Table,
    Picture,
    Text,
    DataBox,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Kind::Worksheet => "Worksheet",
            Kind::Problems => "Problems",
            Kind::Nothing => "Element",
            Kind::Math => "Math",
            Kind::Shape => "Shape",
            Kind::Plot => "Plot",
            Kind::Table => "Table",
            Kind::Picture => "Picture",
            Kind::Text => "Text",
            Kind::DataBox => "Data box",
        }
    }
}

/// The settings the current selection calls for, if any: what the block tab would show.
pub fn wanted(state: &AppState) -> Option<Kind> {
    if shape_controls::selected_shape(state).is_some() {
        Some(Kind::Shape)
    } else if plot_window::selected_plot(state).is_some() {
        Some(Kind::Plot)
    } else if table_window::selected_table(state).is_some() {
        Some(Kind::Table)
    } else if picture_window::selected_picture(state).is_some() {
        Some(Kind::Picture)
    } else if data_box_window::selected(state).is_some() {
        Some(Kind::DataBox)
    } else if text_window::wanted(state) {
        Some(Kind::Text)
    } else if math_panel::selected(state) {
        Some(Kind::Math)
    } else {
        None
    }
}

/// The tab that shows: the one chosen. Nothing but a click, Run checks or Page setup
/// changes it.
pub fn shown_tab(state: &AppState) -> PropertiesTab {
    state.properties_tab
}

/// What the panel shows right now. `None` when it is closed.
pub fn visible(state: &AppState) -> Option<Kind> {
    if !state.properties_open || state.active_sheet().is_none() {
        return None;
    }
    Some(match shown_tab(state) {
        PropertiesTab::Block => wanted(state).unwrap_or(Kind::Nothing),
        PropertiesTab::Worksheet => Kind::Worksheet,
        PropertiesTab::Problems => Kind::Problems,
    })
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
            tabs(ui, state, cmds);
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if kind == Kind::Problems {
                        check::body(ui, state, cmds);
                        return;
                    }
                    problems(ui, state);
                    match kind {
                        Kind::Problems => {}
                        Kind::Nothing => nothing(ui, state),
                        Kind::Worksheet => document_panel::body(ui, state, cmds, out),
                        Kind::Math => math_panel::body(ui, state, out),
                        Kind::Shape => shape_controls::body(ui, state, cmds, out),
                        Kind::Plot => plot_window::body(ui, state, out),
                        Kind::Table => table_window::body(ui, state, cmds, out),
                        Kind::Picture => picture_window::body(ui, state, cmds, out),
                        Kind::Text => text_window::body(ui, state, cmds, out),
                        Kind::DataBox => data_box_window::body(ui, state, out),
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
        RichText::new("PROBLEMS WITH THIS BLOCK")
            .size(type_size::SMALL)
            .color(theme.text_weak),
    );
    for problem in said {
        check::row(ui, &theme, problem.severity, "", &problem.text, false);
    }
    ui.add_space(8.0);
}

/// The block tab when there is no block to show settings for.
fn nothing(ui: &mut egui::Ui, state: &AppState) {
    let weak = state.theme.text_weak;
    let selected = state
        .active_sheet()
        .is_some_and(|s| !s.canvas.selection.is_empty());
    let (head, hint) = if selected {
        (
            "No settings in common.",
            "The selected elements are of different kinds, or have no settings of their own.",
        )
    } else {
        (
            "No element selected.",
            "Select an element on the page to see its settings here.",
        )
    };
    ui.label(RichText::new(head).size(type_size::BODY));
    ui.add_space(2.0);
    ui.label(RichText::new(hint).size(type_size::SMALL).color(weak));
}

/// The panel's one top row, as in the left panel: the tabs, and the close button at the
/// right. The first tab is Element: the selected element's settings (math, shape, plot, ...)
/// or a note that there is none. Then the worksheet's, and its problems with how many there are.
fn tabs(ui: &mut egui::Ui, state: &AppState, cmds: &mut Commands) {
    let theme = state.theme;
    let (errors, warnings) = state.problem_counts();
    let problems = match errors + warnings {
        0 => "Problems".to_owned(),
        n => format!("Problems {n}"),
    };
    // The first tab is always there and always called Element, so the strip does not
    // change as things are selected.
    let mut list = vec![(Kind::Nothing.title().to_owned(), PropertiesTab::Block)];
    list.push(("Worksheet".to_owned(), PropertiesTab::Worksheet));
    list.push((problems, PropertiesTab::Problems));
    let shown = shown_tab(state);
    let current = list.iter().position(|(_, t)| *t == shown).unwrap_or(0);
    let labels: Vec<String> = list.iter().map(|(title, _)| title.clone()).collect();
    let (clicked, closed) =
        widgets::tab_strip(ui, &theme, current, &labels, Some("Close the panel"));
    if let Some(i) = clicked {
        cmds.push(CommandId::PropertiesShow(list[i].1));
    }
    if closed {
        cmds.push(CommandId::ViewProperties);
    }
}

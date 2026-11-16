//! The left panel: a tab strip, and under it the page pictures, Find or the function
//! list. It is the place for lists and tools that help you move around the worksheet
//! (docs/UI_STRUCTURE.md); settings of what is selected stay in the Properties panel.

use eframe::egui::{self, Context, Frame, Ui};

use super::{find, functions, page_list, Commands};
use crate::app::finding::FindCmd;
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::{CommandId, DockTab};
use crate::widgets;

pub fn show(
    ctx: &Context,
    state: &AppState,
    cmds: &mut Commands,
    typed: &mut Vec<FindCmd>,
    out: &mut Vec<CanvasCmd>,
) {
    // The pages and Find are about a worksheet; with none open there is nothing to show.
    if !state.dock_open || state.active.is_none() {
        return;
    }
    let theme = state.theme;
    let frame = Frame::new().fill(theme.surface).inner_margin(8);
    egui::SidePanel::left(egui::Id::new(("dock", state.layout_gen)))
        .default_width(230.0)
        .width_range(190.0..=420.0)
        .resizable(true)
        .frame(frame)
        .show(ctx, |ui| {
            // A panel is saved at its frame's width, and a frame shrinks to its
            // content, so claim the full width or the panel collapses.
            ui.set_min_width(ui.available_width());
            tabs(ui, state, cmds);
            ui.add_space(6.0);
            match state.dock_tab {
                DockTab::Pages => page_list::body(ui, state, cmds, out),
                DockTab::Find => find::body(ui, state, cmds, typed),
                DockTab::Functions => functions::show(ui, state, out),
            }
        });
}

/// The tab strip and the close button.
fn tabs(ui: &mut Ui, state: &AppState, cmds: &mut Commands) {
    let labels: Vec<String> = DockTab::ALL.iter().map(|t| t.title().to_owned()).collect();
    let current = DockTab::ALL
        .iter()
        .position(|t| *t == state.dock_tab)
        .unwrap_or(0);
    let (clicked, closed) =
        widgets::tab_strip(ui, &state.theme, current, &labels, Some("Close the panel"));
    if let Some(i) = clicked {
        cmds.push(CommandId::DockShow(DockTab::ALL[i]));
    }
    if closed {
        cmds.push(CommandId::ViewNavigation);
    }
}

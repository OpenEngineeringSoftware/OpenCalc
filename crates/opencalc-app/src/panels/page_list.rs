//! The Pages tab: add, move and remove pages, and under that a small picture of every
//! page, the one in view marked. Clicking a picture scrolls to that page. It is for moving
//! around: which master a page uses is on the ribbon's Page tab.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui};

use super::Commands;
use crate::app::AppState;
use crate::canvas::page_marks::page_label;
use crate::commands::CommandId;
use crate::theme::type_size;

/// The widest a picture is drawn, whatever the panel's width.
const MAX_WIDTH: f32 = 220.0;

pub fn body(ui: &mut Ui, state: &AppState, cmds: &mut Commands) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let theme = state.theme;
    let pictures = state.page_thumbs.pages(ui.ctx(), sheet.key, &sheet.doc);
    let (current, pages) = state.page;
    let pages = pages.max(1);
    let (page_w, page_h) = sheet.doc.page().size();
    if let Some(id) = sheet.master_view {
        editing_note(ui, state, id);
        return;
    }
    buttons(ui, state, cmds);
    ui.add_space(6.0);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let width = (ui.available_width() - 8.0).clamp(60.0, MAX_WIDTH);
            let size = egui::vec2(width, width * page_h / page_w);
            ui.vertical_centered(|ui| {
                for k in 0..pages {
                    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                    paint_page(ui, rect, pictures.get(k), k + 1 == current, state);
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        cmds.push(CommandId::GoToPage(k as u16));
                    }
                    ui.label(
                        RichText::new(page_label(k))
                            .size(type_size::SMALL)
                            .color(theme.text_weak),
                    );
                    ui.add_space(8.0);
                }
            });
        });
}

/// The page commands, as a row of icon buttons: they act on the page in view.
fn buttons(ui: &mut Ui, state: &AppState, cmds: &mut Commands) {
    let (current, pages) = state.page;
    ui.horizontal(|ui| {
        for (command, on) in [
            (CommandId::DocPageAdd, true),
            (CommandId::DocPageUp, current > 1),
            (CommandId::DocPageDown, current < pages),
            (CommandId::DocPageRemove, pages > 1),
        ] {
            let icon = RichText::new(command.icon().to_string()).size(type_size::BODY);
            let button = ui.add_enabled(on, egui::Button::new(icon));
            if button.on_hover_text(command.label()).clicked() {
                cmds.push(command);
            }
        }
    });
}

/// One page: its picture (or a blank sheet until it is drawn) and an outline, heavier
/// for the page in view.
fn paint_page(
    ui: &Ui,
    rect: Rect,
    picture: Option<&egui::TextureHandle>,
    current: bool,
    state: &AppState,
) {
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, Color32::WHITE);
    if let Some(texture) = picture {
        let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(texture.id(), rect, whole, Color32::WHITE);
    }
    let theme = state.theme;
    let outline = if current {
        Stroke::new(2.0_f32, theme.selection)
    } else {
        Stroke::new(1.0_f32, theme.border)
    };
    painter.rect_stroke(rect, 0.0, outline, StrokeKind::Outside);
}

/// What the Pages tab says while a master is being edited: the pages are not shown, and
/// the ribbon's Master tab closes it.
fn editing_note(ui: &mut Ui, state: &AppState, id: opencalc_core::document::MasterId) {
    let name = state
        .active_sheet()
        .and_then(|s| s.doc.master(id))
        .map_or("", |m| m.name.as_str());
    ui.label(RichText::new(format!("Editing master \"{name}\"")).strong());
    ui.label(
        RichText::new("What you place here shows behind every page that uses this master. Close it from the Master tab.")
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
}

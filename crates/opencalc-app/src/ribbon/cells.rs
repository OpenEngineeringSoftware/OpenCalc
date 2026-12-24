//! The cells of a ribbon column: small items and checkbox rows.

use eframe::egui::{self, Align, Layout, Ui, Vec2};

use super::show::Cx;
use super::widgets::{self as w, SMALL_H};
use super::Item;
use crate::theme::type_size;

pub(super) fn small_item(ui: &mut Ui, cx: &mut Cx, item: &Item, label: Option<&str>, width: f32) {
    let look = cx.look(item.command);
    let resp = w::small_button(ui, cx.theme, look, Some(item.icon), label, width);
    if resp.on_hover_text(cx.tip(item)).clicked() {
        cx.press(item, look);
    }
}

/// Width of a checkbox row: the box, the gap and the label.
pub(super) fn check_width(ui: &Ui, item: &Item) -> f32 {
    4.0 + 16.0 + 8.0 + w::text_width(ui, item.label, type_size::RIBBON_LABEL + 0.5) + 6.0
}

/// An on/off option: a checkbox ticked while its command is active; a click runs the
/// command, which toggles it.
pub(super) fn check_item(ui: &mut Ui, cx: &mut Cx, item: &Item, width: f32) {
    let look = cx.look(item.command);
    let mut on = look.active;
    let layout = Layout::left_to_right(Align::Center);
    let resp = ui
        .allocate_ui_with_layout(Vec2::new(width, SMALL_H), layout, |ui| {
            ui.set_width(width);
            ui.add_space(4.0);
            ui.add_enabled_ui(look.enabled, |ui| {
                let font = egui::FontId::proportional(type_size::RIBBON_LABEL + 0.5);
                ui.style_mut().override_font_id = Some(font);
                crate::widgets::checkbox(ui, cx.theme, &mut on, item.label)
            })
            .inner
        })
        .inner;
    if resp.on_hover_text(cx.tip(item)).changed() {
        cx.press(item, look);
    }
}

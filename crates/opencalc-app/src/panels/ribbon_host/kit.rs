//! Compact controls for the ribbon's value-holding groups: three rows of one small-button
//! height each, the same height as the ribbon's stacked buttons beside them. They are the
//! shared input widgets (`crate::widgets`) at ribbon size, so a field reads the same in the
//! ribbon and in a dialog.

use eframe::egui::{self, Align, Layout, Margin, Response, RichText, Ui, Vec2};

use crate::ribbon::widgets::{self as w, Look, SMALL_H};
use crate::theme::{type_size, Theme};
use crate::widgets;

/// The height of one row.
pub const ROW_H: f32 = SMALL_H;

/// The size of the text in a row's fields and lists: a step above the ribbon's labels.
const FONT: f32 = type_size::RIBBON_LABEL + 0.5;

/// One row of a group, left to right, `ROW_H` high. Controls in it are sized for the ribbon.
pub fn row<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    // Exactly one row high, whatever a control inside asks for, so the groups beside each
    // other and the ribbon itself keep their height.
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), egui::Sense::hover());
    // A child of its own: what it holds cannot move what comes after it.
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    row.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
    row.style_mut().override_font_id = Some(egui::FontId::proportional(FONT));
    row.spacing_mut().interact_size.y = ROW_H;
    row.spacing_mut().button_padding = egui::vec2(6.0, 1.0);
    add(&mut row)
}

/// A row with a caption `label_w` wide, then the control filling the rest.
pub fn labelled<R>(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    label_w: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    row(ui, |ui| {
        caption(ui, theme, label, label_w);
        add(ui)
    })
}

/// A weak caption in a fixed width, so the controls after it line up.
pub fn caption(ui: &mut Ui, theme: &Theme, text: &str, width: f32) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, ROW_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_width(width);
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .size(type_size::RIBBON_LABEL)
                        .color(theme.text_weak),
                )
                .truncate(),
            );
        },
    );
}

/// A weak note on its own row, for a group with nothing to set.
pub fn note(ui: &mut Ui, theme: &Theme, text: &str) {
    row(ui, |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(text)
                    .size(type_size::RIBBON_LABEL)
                    .color(theme.text_weak),
            )
            .truncate(),
        );
    });
}

/// A drop-down filling the rest of the row.
pub fn dropdown(
    ui: &mut Ui,
    theme: &Theme,
    salt: impl std::hash::Hash,
    shown: &str,
    add_items: impl FnOnce(&mut Ui),
) -> Response {
    let width = (ui.available_width() - 4.0).max(40.0);
    widgets::dropdown(ui, theme, salt, shown, width, add_items)
}

/// A drop-down over `options`, filling the rest of the row; the new choice when it changed.
pub fn choose<T: Copy + PartialEq>(
    ui: &mut Ui,
    theme: &Theme,
    salt: impl std::hash::Hash,
    current: T,
    options: &[T],
    text: &dyn Fn(T) -> String,
) -> Option<T> {
    let mut chosen = current;
    dropdown(ui, theme, salt, &text(current), |ui| {
        for option in options {
            ui.selectable_value(&mut chosen, *option, text(*option));
        }
    });
    (chosen != current).then_some(chosen)
}

/// A one-line text field filling the rest of the row.
pub fn field(
    ui: &mut Ui,
    theme: &Theme,
    id: impl std::hash::Hash,
    text: &mut String,
    hint: &str,
    limit: usize,
) -> Response {
    let width = (ui.available_width() - 2.0).max(40.0);
    let edit = egui::TextEdit::singleline(text)
        .id_salt(id)
        .hint_text(hint)
        .char_limit(limit)
        .font(egui::FontId::proportional(FONT))
        .margin(Margin::symmetric(6, 2))
        .desired_width(width);
    widgets::well(ui, theme, |ui| ui.add_sized([width, ROW_H], edit))
}

/// A number to drag or type, `width` wide, with its unit after it.
pub fn number(
    ui: &mut Ui,
    theme: &Theme,
    drag: egui::DragValue<'_>,
    suffix: &str,
    width: f32,
) -> Response {
    ui.allocate_ui_with_layout(
        Vec2::new(width, ROW_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().interact_size.x = width;
            widgets::number_field(ui, theme, drag, suffix)
        },
    )
    .inner
}

/// A square icon button that stays lit while `on`.
pub fn toggle(
    ui: &mut Ui,
    theme: &Theme,
    icon: char,
    on: bool,
    enabled: bool,
    tip: &str,
) -> Response {
    let look = Look {
        enabled,
        active: on,
    };
    w::small_button(ui, theme, look, Some(icon), None, SMALL_H).on_hover_text(tip)
}

/// A small button with an icon and a label.
pub fn button(
    ui: &mut Ui,
    theme: &Theme,
    icon: char,
    label: &str,
    enabled: bool,
    tip: &str,
) -> Response {
    let look = Look {
        enabled,
        active: false,
    };
    let width = w::small_width(ui, true, Some(label));
    w::small_button(ui, theme, look, Some(icon), Some(label), width).on_hover_text(tip)
}

/// A checkbox on one row.
pub fn check(ui: &mut Ui, theme: &Theme, value: &mut bool, label: &str, tip: &str) -> Response {
    ui.scope(|ui| {
        ui.style_mut().override_font_id = Some(egui::FontId::proportional(FONT));
        widgets::checkbox(ui, theme, value, label).on_hover_text(tip)
    })
    .inner
}

/// A colour well filling the rest of the row (or `width`, whichever is less).
pub fn colour(
    ui: &mut Ui,
    theme: &Theme,
    id: egui::Id,
    current: Option<opencalc_core::document::Colour>,
    auto: [u8; 4],
    none_label: &str,
    width: f32,
) -> Option<crate::panels::colour_picker::Pick> {
    let width = width.min(ui.available_width());
    ui.allocate_ui_with_layout(
        Vec2::new(width, ROW_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.set_width(width);
            crate::panels::colour_picker::button(ui, id, current, auto, none_label, theme)
        },
    )
    .inner
}

/// A small button that opens a popover under it, for settings too rare for a row of their
/// own. The popover stays open while it is used and closes on a click outside or Escape.
pub fn popover(
    ui: &mut Ui,
    theme: &Theme,
    id: egui::Id,
    icon: char,
    label: &str,
    tip: &str,
    add: impl FnOnce(&mut Ui),
) {
    let open = ui.memory(|m| m.is_popup_open(id));
    let look = Look {
        enabled: true,
        active: open,
    };
    let shown = (!label.is_empty()).then_some(label);
    let width = w::small_width(ui, true, shown) + w::ARROW_W;
    let resp = w::small_button(ui, theme, look, None, None, width);
    let shown = (!label.is_empty()).then_some(label);
    w::paint_small(ui, resp.rect, theme, look, Some(icon), shown);
    let arrow = egui::Rect::from_min_size(
        egui::pos2(resp.rect.max.x - w::ARROW_W, resp.rect.min.y),
        Vec2::new(w::ARROW_W, resp.rect.height()),
    );
    w::paint_arrow(ui, arrow, theme, look);
    let resp = resp.on_hover_text(tip);
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    egui::popup::popup_below_widget(
        ui,
        id,
        &resp,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(220.0);
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            add(ui);
        },
    );
}

//! Themed input widgets, shared with OpenDraft's `opendraft-ui/src/widgets.rs` in look and
//! behaviour: a dark well with a thin border for every field and drop-down, a filled box for a
//! checked checkbox, pill buttons, underlined tabs and one label-and-control row.
//!
//! They wrap egui's own widgets, so editing behaviour (selection, IME, undo) is unchanged:
//! only the look and the sizing are decided here. A panel never sets a width or a fill of
//! its own. (TECH_DEBT TD-UI: this lives in the app crate until the theme moves to an
//! `opencalc-ui` crate, and the three apps' widgets are one copy.)

use eframe::egui::{
    self, Align2, Button, CornerRadius, FontId, Margin, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, TextWrapMode, Ui,
};

use crate::icons;
use crate::theme::{focus_ring, metrics, type_size, Theme};

mod dialog;
mod nav;

pub use dialog::dialog;
pub use nav::{segmented, tab_strip};

/// Width of the label column in a [`property_row`] (12 spacing units, as in OpenDraft).
pub const LABEL_WIDTH: f32 = metrics::SPACING * 12.0;

/// Pill radius of the buttons: half the control height.
const PILL: u8 = (metrics::CONTROL_HEIGHT / 2.0) as u8;

/// Filled accent button for the one default action of a dialog or panel.
pub fn primary_button(ui: &mut Ui, theme: &Theme, text: &str) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.style_mut().visuals.widgets;
        let states = [
            (&mut w.inactive, theme.accent),
            (&mut w.hovered, theme.accent_hover),
            (&mut w.active, theme.accent_pressed),
        ];
        for (state, fill) in states {
            state.weak_bg_fill = fill;
            state.bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke = Stroke::new(1.0_f32, theme.text_on_accent);
        }
        ui.add(
            Button::new(RichText::new(text).strong())
                .corner_radius(CornerRadius::same(PILL))
                .min_size(egui::vec2(metrics::SPACING * 8.0, metrics::CONTROL_HEIGHT)),
        )
    })
    .inner
}

/// Outlined, transparent pill for the other actions (Cancel, Close, Clear).
pub fn secondary_button(ui: &mut Ui, theme: &Theme, text: &str) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.style_mut().visuals.widgets;
        w.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        w.inactive.bg_stroke = Stroke::new(1.5_f32, theme.text);
        w.hovered.weak_bg_fill = theme.raised_high;
        w.hovered.bg_stroke = Stroke::new(1.5_f32, theme.text);
        w.active.bg_stroke = Stroke::new(1.5_f32, theme.text);
        ui.add(
            Button::new(RichText::new(text).strong())
                .corner_radius(CornerRadius::same(PILL))
                .min_size(egui::vec2(metrics::SPACING * 8.0, metrics::CONTROL_HEIGHT)),
        )
    })
    .inner
}

/// Style the scoped `ui` so inputs are dark wells with a thin border and an accent focus
/// border. Call inside `ui.scope`; [`well`] does.
fn input_well_style(ui: &mut Ui, theme: &Theme) {
    let v = ui.visuals_mut();
    v.selection.stroke = Stroke::new(1.5_f32, theme.selection);
    let w = &mut v.widgets;
    let states = [
        (&mut w.inactive, theme.border),
        (&mut w.hovered, theme.border_strong),
        (&mut w.active, theme.selection),
        (&mut w.open, theme.selection),
    ];
    for (state, border) in states {
        state.weak_bg_fill = theme.base;
        state.bg_fill = theme.base;
        state.bg_stroke = Stroke::new(1.0_f32, border);
    }
}

/// Run `add` with input-well styling: use it round an egui `TextEdit`, `DragValue` or
/// `ComboBox` that needs more settings than the helpers below.
pub fn well<R>(ui: &mut Ui, theme: &Theme, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        input_well_style(ui, theme);
        add(ui)
    })
    .inner
}

/// Add a prepared `TextEdit` as a dark well: for a field that needs more than a hint (a
/// character limit, a width, a font). The caller's builder keeps its own settings.
pub fn edit(ui: &mut Ui, theme: &Theme, field: egui::TextEdit<'_>) -> Response {
    well(ui, theme, |ui| {
        ui.add(field.margin(Margin::symmetric(8, 5)))
    })
}

/// Like [`edit`], at exactly `width` wide: a cell in a row of cells.
pub fn edit_sized(ui: &mut Ui, theme: &Theme, width: f32, field: egui::TextEdit<'_>) -> Response {
    well(ui, theme, |ui| {
        ui.add_sized(
            [width, metrics::CONTROL_HEIGHT],
            field.margin(Margin::symmetric(8, 5)),
        )
    })
}

/// A two-column grid of `label | control` rows. The label column is [`LABEL_WIDTH`] wide, so
/// the controls of every form in every panel start at the same place; add rows with
/// `ui.label(..)`, the control, then `ui.end_row()`.
pub fn form<R>(ui: &mut Ui, id: impl std::hash::Hash, add_rows: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Grid::new(id)
        .num_columns(2)
        .min_col_width(LABEL_WIDTH)
        .spacing([metrics::SPACING, metrics::SPACING * 0.75])
        .show(ui, add_rows)
        .inner
}

/// A number you can drag or type, in a well, with its unit after it (`12.5 mm`).
pub fn number_field(
    ui: &mut Ui,
    theme: &Theme,
    drag: egui::DragValue<'_>,
    suffix: &str,
) -> Response {
    well(ui, theme, |ui| {
        ui.spacing_mut().interact_size.x = metrics::SPACING * 8.0;
        let drag = if suffix.is_empty() {
            drag
        } else {
            drag.suffix(format!(" {suffix}"))
        };
        ui.add(drag)
    })
}

/// A drop-down in a well with a chevron, `width` wide: pass `ui.available_width()` to fill
/// a row. `add_items` lists the choices (usually `selectable_value`).
pub fn dropdown(
    ui: &mut Ui,
    theme: &Theme,
    id_salt: impl std::hash::Hash,
    selected: &str,
    width: f32,
    add_items: impl FnOnce(&mut Ui),
) -> Response {
    well(ui, theme, |ui| {
        ui.spacing_mut().button_padding = egui::vec2(metrics::SPACING, 4.0);
        egui::ComboBox::from_id_salt(id_salt)
            .selected_text(selected)
            .width(width)
            .icon(|ui, rect, visuals, _open, _dir| {
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    icons::CHEVRON_DOWN,
                    FontId::proportional(14.0),
                    visuals.fg_stroke.color,
                );
            })
            .show_ui(ui, add_items)
            .response
    })
}

/// A drop-down over `(value, label)` pairs that writes the choice into `value`.
pub fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    theme: &Theme,
    id_salt: impl std::hash::Hash,
    value: &mut T,
    options: &[(T, String)],
) -> bool {
    let shown = options
        .iter()
        .find(|(o, _)| o == value)
        .map_or("", |(_, l)| l.as_str());
    let before = *value;
    dropdown(ui, theme, id_salt, shown, ui.available_width(), |ui| {
        for (option, label) in options {
            ui.selectable_value(value, *option, label.as_str());
        }
    });
    *value != before
}

/// A checkbox that reads as one: an empty well when off, an accent box with a tick when on.
/// The label is clickable and wraps beside the box, not under it.
pub fn checkbox(ui: &mut Ui, theme: &Theme, value: &mut bool, label: &str) -> Response {
    const BOX: f32 = 16.0;
    const GAP: f32 = 8.0;
    let enabled = ui.is_enabled();
    let colour = if enabled {
        theme.text
    } else {
        theme.text_disabled
    };
    let galley = egui::WidgetText::from(RichText::new(label).color(colour)).into_galley(
        ui,
        Some(TextWrapMode::Wrap),
        (ui.available_width() - BOX - GAP).max(40.0),
        egui::TextStyle::Body,
    );
    let height = galley.size().y.max(metrics::CONTROL_HEIGHT - 4.0);
    let (rect, mut response) = ui.allocate_exact_size(
        egui::vec2(BOX + GAP + galley.size().x, height),
        Sense::click(),
    );
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let first_line = galley.rows.first().map_or(height, |r| r.height());
    let top = rect.top() + (first_line.max(BOX) - BOX) / 2.0;
    let box_rect = Rect::from_min_size(egui::pos2(rect.left(), top), egui::vec2(BOX, BOX));
    let radius = CornerRadius::same(3);
    let (fill, border) = match (*value, enabled) {
        (true, true) => (theme.accent, theme.accent),
        (false, true) if response.hovered() => (theme.raised_high, theme.border_strong),
        (false, true) => (theme.base, theme.border_strong),
        (_, false) => (theme.base, theme.border),
    };
    ui.painter().rect_filled(box_rect, radius, fill);
    ui.painter().rect_stroke(
        box_rect,
        radius,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    if *value {
        let c = box_rect.center();
        let tick = [
            c + egui::vec2(-4.0, 0.5),
            c + egui::vec2(-1.2, 3.3),
            c + egui::vec2(4.2, -3.0),
        ];
        let colour = if enabled {
            theme.text_on_accent
        } else {
            theme.text_disabled
        };
        ui.painter().add(egui::Shape::line(
            tick.to_vec(),
            Stroke::new(2.0_f32, colour),
        ));
    }
    ui.painter().galley(
        egui::pos2(rect.left() + BOX + GAP, rect.top()),
        galley,
        colour,
    );
    if response.has_focus() {
        focus_ring(ui.painter(), box_rect, theme);
    }
    response
}

/// One `label   [control]` row for panels. The label column has a fixed width so controls
/// line up down the panel, and the control fills the rest of the row.
pub fn property_row<R>(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    add_control: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(LABEL_WIDTH, metrics::CONTROL_HEIGHT),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.add(egui::Label::new(RichText::new(label).color(theme.text_weak)).truncate());
            },
        );
        add_control(ui)
    })
    .inner
}

/// A small all-caps weak heading that starts a group of rows, with room above it.
pub fn section_header(ui: &mut Ui, theme: &Theme, text: &str) -> Response {
    ui.add_space(metrics::SPACING);
    ui.label(
        RichText::new(text.to_uppercase())
            .size(type_size::SMALL)
            .color(theme.text_weak),
    )
}

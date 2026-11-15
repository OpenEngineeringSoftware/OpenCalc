//! Navigation widgets: underlined tabs and a segmented choice.

use eframe::egui::{self, Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::icons;
use crate::theme::{focus_ring, metrics, type_size, Theme};

/// Text tabs with an accent underline on the current one. Returns the index clicked, if it
/// is not the current one. `close` adds a close button at the right end.
pub fn tab_strip(
    ui: &mut Ui,
    theme: &Theme,
    current: usize,
    labels: &[String],
    close: Option<&str>,
) -> (Option<usize>, bool) {
    let mut clicked = None;
    let mut closed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, label) in labels.iter().enumerate() {
            let on = current == i;
            let galley = ui.painter().layout_no_wrap(
                label.clone(),
                FontId::proportional(type_size::BODY),
                theme.text,
            );
            let pad = egui::vec2(metrics::SPACING, 0.0);
            let size = egui::vec2(galley.size().x + pad.x * 2.0, metrics::CONTROL_HEIGHT);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            let colour = if on || response.hovered() {
                theme.text
            } else {
                theme.text_weak
            };
            let at = egui::pos2(rect.left() + pad.x, rect.center().y - galley.size().y / 2.0);
            ui.painter().galley(at, galley, colour);
            if on {
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        egui::pos2(rect.left() + pad.x / 2.0, rect.bottom() - 2.0),
                        egui::pos2(rect.right() - pad.x / 2.0, rect.bottom()),
                    ),
                    0.0,
                    theme.selection,
                );
            }
            if response.has_focus() {
                focus_ring(ui.painter(), rect.shrink(1.0), theme);
            }
            if response.clicked() && !on {
                clicked = Some(i);
            }
        }
        if let Some(tip) = close {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(metrics::CONTROL_HEIGHT, metrics::CONTROL_HEIGHT),
                    Sense::click(),
                );
                if response.hovered() {
                    ui.painter().rect_filled(
                        rect,
                        CornerRadius::same(metrics::RADIUS),
                        theme.raised_high,
                    );
                }
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    icons::CLOSE,
                    FontId::proportional(14.0),
                    theme.text_weak,
                );
                if response.has_focus() {
                    focus_ring(ui.painter(), rect, theme);
                }
                closed = response.on_hover_text(tip).clicked();
            });
        }
    });
    (clicked, closed)
}

/// Several exclusive choices in one rounded strip: the chosen one filled with the accent.
/// Returns the index chosen this frame.
pub fn segmented(ui: &mut Ui, theme: &Theme, current: usize, labels: &[&str]) -> Option<usize> {
    let mut chosen = None;
    let radius = CornerRadius::same(metrics::RADIUS);
    let widths: Vec<f32> = labels
        .iter()
        .map(|l| {
            ui.painter()
                .layout_no_wrap(
                    (*l).to_owned(),
                    FontId::proportional(type_size::BODY),
                    theme.text,
                )
                .size()
                .x
                + metrics::SPACING * 2.0
        })
        .collect();
    let total: f32 = widths.iter().sum();
    let (outer, _) =
        ui.allocate_exact_size(egui::vec2(total, metrics::CONTROL_HEIGHT), Sense::hover());
    ui.painter().rect_filled(outer, radius, theme.base);
    let mut x = outer.left();
    for (i, label) in labels.iter().enumerate() {
        let rect = Rect::from_min_size(
            egui::pos2(x, outer.top()),
            egui::vec2(widths[i], outer.height()),
        );
        x += widths[i];
        let response = ui.interact(rect, ui.id().with(("segment", i)), Sense::click());
        let on = i == current;
        if on {
            ui.painter()
                .rect_filled(rect.shrink(2.0), radius, theme.accent);
        } else if response.hovered() {
            ui.painter()
                .rect_filled(rect.shrink(2.0), radius, theme.raised_high);
        }
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(type_size::BODY),
            if on { theme.text_on_accent } else { theme.text },
        );
        if response.has_focus() {
            focus_ring(ui.painter(), rect, theme);
        }
        if response.clicked() && !on {
            chosen = Some(i);
        }
    }
    ui.painter().rect_stroke(
        outer,
        radius,
        Stroke::new(1.0_f32, theme.border),
        StrokeKind::Inside,
    );
    chosen
}

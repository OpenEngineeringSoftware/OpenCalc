//! Status bar: the page, the calculation indicator, and at the
//! right the zoom slider. Grid, snap, units and automatic calculation live on the
//! ribbon; errors show on the regions themselves.

use eframe::egui::{self, RichText, Ui, Vec2};

use super::Commands;
use crate::app::AppState;
use crate::canvas::view::{MAX_ZOOM, MIN_ZOOM};
use crate::commands::CommandId;
use crate::ribbon::widgets::{self as w, Look};
use crate::theme::type_size;

/// How long a note stays on the status bar.
const NOTICE_SECONDS: f32 = 4.0;

/// The error and warning counts of the worksheet; a click lists them.
fn problems(ui: &mut Ui, state: &AppState, out: &mut Commands) {
    let theme = state.theme;
    let (errors, warnings) = state.problem_counts();
    let plural = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    for (n, one, icon, colour) in [
        (errors, "error", crate::icons::CLOSE, theme.error),
        (warnings, "warning", crate::icons::WARNING, theme.warning),
    ] {
        if n == 0 {
            continue;
        }
        let text = RichText::new(format!("{icon} {}", plural(n, one)))
            .color(colour)
            .size(type_size::BODY);
        if ui
            .add(egui::Button::new(text).frame(false))
            .on_hover_text("List the problems")
            .clicked()
        {
            out.push(CommandId::CalcCheck);
        }
    }
}

pub fn show(ui: &mut Ui, state: &AppState, out: &mut Commands) {
    let theme = state.theme;
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);
        if state.active.is_some() {
            let (page, pages) = state.page;
            let editing = state.active_sheet().and_then(|s| {
                let id = s.master_view?;
                Some(format!("Editing master \"{}\"", s.doc.master(id)?.name))
            });
            ui.label(
                RichText::new(editing.unwrap_or_else(|| format!("Page {page} of {pages}")))
                    .color(theme.text_weak)
                    .size(type_size::BODY),
            );
        }
        if state.stale_notice() {
            // Numbers that no longer match the inputs: say so where it cannot be
            // missed, and let a click put it right.
            let text = RichText::new(format!(
                "{}  Results out of date. Recalculate (Ctrl+F9)",
                crate::icons::WARNING
            ))
            .color(theme.warning)
            .strong()
            .size(type_size::BODY);
            if ui
                .add(egui::Button::new(text).frame(false))
                .on_hover_text("Calculate the worksheet now")
                .clicked()
            {
                out.push(CommandId::CalcAll);
            }
        } else {
            // With no worksheet open there is nothing to calculate.
            let text = if state.active.is_some() {
                state.calc_label()
            } else {
                "Ready"
            };
            ui.label(
                RichText::new(text)
                    .color(theme.text_weak)
                    .size(type_size::BODY),
            );
        }
        problems(ui, state, out);
        if let Some((text, made)) = &state.notice {
            let left = NOTICE_SECONDS - made.elapsed().as_secs_f32();
            if left > 0.0 {
                ui.label(RichText::new(text).color(theme.text).size(type_size::BODY));
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f32(left));
            }
        }
        if state.active_sheet().is_some_and(|s| s.canvas.pen.is_some()) {
            ui.label(
                RichText::new(
                    "Drag to draw. Shift: equal sides. Ctrl: from the centre. Esc: cancel.",
                )
                .color(theme.text)
                .size(type_size::BODY),
            );
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if state.active.is_none() {
                return;
            }
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
            // Right to left: what is placed first is rightmost.
            let percent = state.zoom_percent();
            let reset = egui::Button::new(format!("{percent:.0}%")).frame(false);
            if ui.add(reset).on_hover_text("Reset zoom to 100%").clicked() {
                out.push(CommandId::ViewZoom100);
            }
            // The slider is on a log scale so each step is the same ratio.
            let mut value = percent.clamp(MIN_ZOOM * 100.0, MAX_ZOOM * 100.0);
            ui.spacing_mut().slider_width = 140.0;
            let slider = egui::Slider::new(&mut value, MIN_ZOOM * 100.0..=MAX_ZOOM * 100.0)
                .logarithmic(true)
                .show_value(false);
            if ui.add(slider).on_hover_text("Zoom").changed() {
                out.push(CommandId::ZoomTo(value.round() as u16));
            }
            if mode_button(
                ui,
                &theme,
                CommandId::ViewZoomFit,
                None,
                false,
                "Fit the page to the window",
            ) {
                out.push(CommandId::ViewZoomFit);
            }
            divider(ui);
            let print_tip = if state.render {
                "Print view: the page as it will print. Click for Draft view."
            } else {
                "Draft view. Click for Print view: the page as it will print."
            };
            let print = CommandId::ViewRender;
            if mode_button(
                ui,
                &theme,
                print,
                Some(print.label()),
                state.render,
                print_tip,
            ) {
                out.push(print);
            }
            divider(ui);
            if mode_button(
                ui,
                &theme,
                CommandId::ViewSnap,
                None,
                state.snap,
                "Snap to the grid",
            ) {
                out.push(CommandId::ViewSnap);
            }
            if mode_button(
                ui,
                &theme,
                CommandId::ViewGrid,
                None,
                state.show_grid,
                "Show the grid",
            ) {
                out.push(CommandId::ViewGrid);
            }
        });
    });
}

/// A thin vertical line between groups of controls in the bar.
fn divider(ui: &mut Ui) {
    ui.add(egui::Separator::default().vertical().spacing(10.0));
}

/// A mode button in the bar: an icon (and a label), lit when the mode is on, in the same
/// look as the ribbon's toggles. True when clicked.
fn mode_button(
    ui: &mut Ui,
    theme: &crate::theme::Theme,
    command: CommandId,
    label: Option<&str>,
    on: bool,
    tip: &str,
) -> bool {
    let look = Look {
        enabled: true,
        active: on,
    };
    let width = w::small_width(ui, true, label);
    w::small_button(ui, theme, look, Some(command.icon()), label, width)
        .on_hover_text(tip)
        .clicked()
}

//! The Plot tab's Axes and Show groups: axis captions, limits and log scales, the grid,
//! the legend, and the larger window to explore the plot in.

use eframe::egui::{Id, Ui};
use opencalc_core::document::{LegendMode, MathRegion, PlotKind, PlotOptions};

use super::kit;
use super::plot::{selected_plot, send, text, LABEL_W};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::icons;
use crate::theme::Theme;
use crate::widgets;

/// The captions of the axes, and their limits and scales in a popover.
pub fn axes(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_plot(state) else {
        return;
    };
    let polar = spec.options.kind == PlotKind::Polar;
    let x = if polar { "Angle" } else { "x" };
    let y = if polar { "Radius" } else { "y" };
    kit::labelled(ui, theme, x, LABEL_W, |ui| {
        text(
            ui,
            theme,
            out,
            id,
            ("plot-x-label", &spec.x_label, "caption"),
            &|t| spec.clone().with_labels(t, &spec.y_label),
        );
    });
    kit::labelled(ui, theme, y, LABEL_W, |ui| {
        text(
            ui,
            theme,
            out,
            id,
            ("plot-y-label", &spec.y_label, "caption"),
            &|t| spec.clone().with_labels(&spec.x_label, t),
        );
    });
    kit::row(ui, |ui| {
        ui.add_space(LABEL_W + 4.0);
        let pop = Id::new(("plot-scales", id.0));
        let tip = "Where the axes start and end, and logarithmic scales";
        kit::popover(ui, theme, pop, icons::LIMITS, "Limits", tip, |ui| {
            scales(ui, state, theme, out);
        });
    });
}

/// Axis limits (blank for automatic), log scales and the right axis caption.
fn scales(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_plot(state) else {
        return;
    };
    let o: &PlotOptions = &spec.options;
    let polar = o.kind == PlotKind::Polar;
    ui.label("Leave a limit blank for automatic.");
    let limits: [(&str, &MathRegion); 6] = [
        ("x from", &o.x_min),
        ("x to", &o.x_max),
        ("y from", &o.y_min),
        (if polar { "Outer radius" } else { "y to" }, &o.y_max),
        ("Right from", &o.y2_min),
        ("Right to", &o.y2_max),
    ];
    for (n, (label, current)) in limits.into_iter().enumerate() {
        // A polar plot has one limit: how far out the outer ring goes.
        if polar && n != 3 {
            continue;
        }
        kit::labelled(ui, theme, label, 76.0, |ui| {
            let salt = format!("plot-limit-{n}");
            text(
                ui,
                theme,
                out,
                id,
                (&salt, current.source(), "automatic"),
                &|t| {
                    let m = MathRegion::new(t);
                    let mut options = o.clone();
                    match n {
                        0 => options.x_min = m,
                        1 => options.x_max = m,
                        2 => options.y_min = m,
                        3 => options.y_max = m,
                        4 => options.y2_min = m,
                        _ => options.y2_max = m,
                    }
                    spec.clone().with_options(options)
                },
            );
        });
    }
    if polar {
        return;
    }
    if spec.uses_right_axis() {
        kit::labelled(ui, theme, "Right caption", 76.0, |ui| {
            let now = &o.y2_label;
            text(
                ui,
                theme,
                out,
                id,
                ("plot-y2-label", now, "caption"),
                &|t| spec.clone().with_y2_label(t),
            );
        });
    }
    let (mut x_log, mut y_log, mut y2_log) = (o.x_log, o.y_log, o.y2_log);
    widgets::checkbox(ui, theme, &mut x_log, "Logarithmic x axis");
    widgets::checkbox(ui, theme, &mut y_log, "Logarithmic y axis");
    widgets::checkbox(ui, theme, &mut y2_log, "Logarithmic right axis");
    if (x_log, y_log, y2_log) != (o.x_log, o.y_log, o.y2_log) {
        let options = PlotOptions {
            x_log,
            y_log,
            y2_log,
            ..o.clone()
        };
        send(out, id, spec.clone().with_options(options));
    }
}

/// Grid, legend, and the explorer window.
pub fn show(
    ui: &mut Ui,
    state: &AppState,
    theme: &Theme,
    cmds: &mut Vec<CommandId>,
    out: &mut Vec<CanvasCmd>,
) {
    let Some((id, spec)) = selected_plot(state) else {
        return;
    };
    let o = &spec.options;
    kit::row(ui, |ui| {
        let mut grid = o.grid;
        if kit::check(ui, theme, &mut grid, "Grid", "Grid lines behind the plot").changed() {
            let options = PlotOptions {
                grid,
                ..(**o).clone()
            };
            send(out, id, spec.clone().with_options(options));
        }
    });
    let picked = kit::labelled(ui, theme, "Legend", 42.0, |ui| {
        kit::choose(
            ui,
            theme,
            ("plot-legend", id.0),
            o.legend,
            &LegendMode::ALL,
            &|m| m.label().to_owned(),
        )
    });
    if let Some(legend) = picked {
        let options = PlotOptions {
            legend,
            ..(**o).clone()
        };
        send(out, id, spec.clone().with_options(options));
    }
    kit::row(ui, |ui| {
        let tip = "A larger window: hover for values, scroll to zoom, drag to pan";
        if kit::button(ui, theme, icons::SCALING, "Explore", true, tip).clicked() {
            cmds.push(CommandId::PlotExplore);
        }
    });
}

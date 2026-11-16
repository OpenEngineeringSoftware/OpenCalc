//! The Plot tab's Plot, Series and Series style groups. A plot has several series; the
//! Series group picks the one the other controls act on (remembered per plot while the app
//! runs). Each change is an edit of the whole spec, built from the current one, so nothing
//! here keeps the document's state.

use eframe::egui::{self, Id, Ui};
use opencalc_core::document::{
    Marker, PlotKind, PlotOptions, PlotSpec, RegionId, RegionKind, SeriesKind, SeriesStyle, YAxis,
    MAX_SERIES, PALETTE_SIZE,
};
use opencalc_core::edit::Edit;

use super::{kit, single};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::icons;
use crate::theme::Theme;

pub(super) const LABEL_W: f32 = 44.0;

/// The single selected plot region, if that is what is selected.
pub fn selected_plot(state: &AppState) -> Option<(RegionId, &PlotSpec)> {
    single(state, |k| match k {
        RegionKind::Plot(spec) => Some(spec),
        _ => None,
    })
}

/// Replace the plot's spec with `spec`, as one undo step.
pub(super) fn send(out: &mut Vec<CanvasCmd>, id: RegionId, spec: PlotSpec) {
    out.push(CanvasCmd::Edit(Edit::SetPlot {
        id,
        spec: Box::new(spec),
    }));
    out.push(CanvasCmd::Seal);
}

/// A text field of the plot. Each keystroke is an edit; losing focus ends the run, so a
/// whole field is one undo step (see `History`).
pub(super) fn text(
    ui: &mut Ui,
    theme: &Theme,
    out: &mut Vec<CanvasCmd>,
    id: RegionId,
    (salt, now, hint): (&str, &str, &str),
    make: &dyn Fn(&str) -> PlotSpec,
) {
    let mut buffer = now.to_owned();
    let limit = opencalc_core::persist::MAX_TEXT_CHARS;
    let r = kit::field(ui, theme, (salt, id.0), &mut buffer, hint, limit);
    if r.changed() {
        out.push(CanvasCmd::Edit(Edit::SetPlot {
            id,
            spec: Box::new(make(&buffer)),
        }));
    }
    if r.lost_focus() {
        out.push(CanvasCmd::Seal);
    }
}

/// The series the Series and Series style groups act on.
fn current(ui: &Ui, id: RegionId, spec: &PlotSpec) -> usize {
    let k: usize = ui
        .ctx()
        .data(|d| d.get_temp(Id::new(("plot-series", id.0))))
        .unwrap_or(0);
    k.min(spec.series.len().saturating_sub(1))
}

fn set_current(ui: &Ui, id: RegionId, k: usize) {
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(("plot-series", id.0)), k));
}

/// Plot type, title and the x values (or angles) the series are drawn against.
pub fn data(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_plot(state) else {
        return;
    };
    let polar = spec.options.kind == PlotKind::Polar;
    let picked = kit::labelled(ui, theme, "Type", LABEL_W, |ui| {
        kit::choose(
            ui,
            theme,
            ("plot-type", id.0),
            spec.options.kind,
            &PlotKind::ALL,
            &|k| k.label().to_owned(),
        )
    });
    if let Some(kind) = picked {
        let options = PlotOptions {
            kind,
            ..(*spec.options).clone()
        };
        send(out, id, spec.clone().with_options(options));
    }
    kit::labelled(ui, theme, "Title", LABEL_W, |ui| {
        text(
            ui,
            theme,
            out,
            id,
            ("plot-title", &spec.title, "none"),
            &|t| spec.clone().with_title(t),
        );
    });
    let (label, hint) = if polar {
        ("Angles", "30 deg works")
    } else {
        ("x", "e.g. 0..10")
    };
    kit::labelled(ui, theme, label, LABEL_W, |ui| {
        text(
            ui,
            theme,
            out,
            id,
            ("plot-x", spec.x.source(), hint),
            &|t| spec.clone().with_x(t),
        );
    });
}

/// Which series; its values; its name in the legend.
pub fn series(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_plot(state) else {
        return;
    };
    let polar = spec.options.kind == PlotKind::Polar;
    let k = current(ui, id, spec);
    let name = |n: usize| format!("{} {}", if polar { "Radius" } else { "Series" }, n + 1);
    kit::row(ui, |ui| {
        let width = ui.available_width() - 2.0 * (kit::ROW_H + 4.0);
        let mut chosen = k;
        ui.allocate_ui(egui::vec2(width, kit::ROW_H), |ui| {
            kit::dropdown(ui, theme, ("plot-series-pick", id.0), &name(k), |ui| {
                for n in 0..spec.series.len() {
                    ui.selectable_value(&mut chosen, n, name(n));
                }
            });
        });
        if chosen != k {
            set_current(ui, id, chosen);
        }
        let more = spec.series.len() < MAX_SERIES;
        if kit::toggle(ui, theme, icons::CIRCLE_PLUS, false, more, "Add a series").clicked() && more
        {
            let next = spec.series.len();
            send(out, id, spec.clone().with_series(next, ""));
            set_current(ui, id, next);
        }
        let fewer = spec.series.len() > 1;
        if kit::toggle(
            ui,
            theme,
            icons::CIRCLE_MINUS,
            false,
            fewer,
            "Remove this series",
        )
        .clicked()
            && fewer
        {
            send(out, id, spec.clone().without_series(k));
            set_current(ui, id, k.saturating_sub(1));
        }
    });
    let Some(values) = spec.series.get(k) else {
        return;
    };
    let label = if polar { "Radius" } else { "y" };
    kit::labelled(ui, theme, label, LABEL_W, |ui| {
        let now = values.source();
        text(ui, theme, out, id, ("plot-y", now, "e.g. sin(x)"), &|t| {
            spec.clone().with_series(k, t)
        });
    });
    let style = spec.style(k);
    kit::labelled(ui, theme, "Name", LABEL_W, |ui| {
        text(
            ui,
            theme,
            out,
            id,
            ("plot-name", &style.name, "in the legend"),
            &|t| {
                let new = SeriesStyle {
                    name: t.to_owned(),
                    ..style.clone()
                };
                spec.clone().with_style(k, new)
            },
        );
    });
}

/// How the chosen series is drawn: lines or markers, which marker, its colour, and which
/// axis it is measured on.
pub fn style(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_plot(state) else {
        return;
    };
    let k = current(ui, id, spec);
    let style = spec.style(k);
    let restyle = |new: SeriesStyle| spec.clone().with_style(k, new);
    let picked = kit::labelled(ui, theme, "Draw", LABEL_W, |ui| {
        kit::choose(
            ui,
            theme,
            ("plot-kind", id.0),
            style.kind,
            &SeriesKind::ALL,
            &|o| o.label().to_owned(),
        )
    });
    if let Some(kind) = picked {
        send(
            out,
            id,
            restyle(SeriesStyle {
                kind,
                ..style.clone()
            }),
        );
    }
    let marked = matches!(
        style.kind,
        SeriesKind::Markers | SeriesKind::LineMarkers | SeriesKind::Stem
    );
    let picked = kit::labelled(ui, theme, "Marker", LABEL_W, |ui| {
        ui.add_enabled_ui(marked, |ui| {
            kit::choose(
                ui,
                theme,
                ("plot-marker", id.0),
                style.marker,
                &Marker::ALL,
                &|o| o.label().to_owned(),
            )
        })
        .inner
    });
    if let Some(marker) = picked {
        send(
            out,
            id,
            restyle(SeriesStyle {
                marker,
                ..style.clone()
            }),
        );
    }
    let colours: Vec<Option<u8>> = std::iter::once(None)
        .chain((0..PALETTE_SIZE).map(Some))
        .collect();
    let polar = spec.options.kind == PlotKind::Polar;
    kit::row(ui, |ui| {
        kit::caption(ui, theme, "Colour", LABEL_W);
        let width = if polar {
            ui.available_width()
        } else {
            ui.available_width() - 56.0
        };
        let picked = ui
            .allocate_ui(egui::vec2(width, kit::ROW_H), |ui| {
                kit::choose(
                    ui,
                    theme,
                    ("plot-colour", id.0),
                    style.colour,
                    &colours,
                    &|c| match c {
                        None => "Automatic".to_owned(),
                        Some(n) => format!("\u{25a0} {}", n + 1),
                    },
                )
            })
            .inner;
        if let Some(colour) = picked {
            send(
                out,
                id,
                restyle(SeriesStyle {
                    colour,
                    ..style.clone()
                }),
            );
        }
        if !polar {
            own_axis(ui, theme, out, id, spec, k);
        }
    });
}

/// Which y axis series `k` is measured on, and its own x values: a popover, as both are
/// rare.
fn own_axis(
    ui: &mut Ui,
    theme: &Theme,
    out: &mut Vec<CanvasCmd>,
    id: RegionId,
    spec: &PlotSpec,
    k: usize,
) {
    let style = spec.style(k);
    let pop = Id::new(("plot-series-more", id.0));
    let tip = "The axis this series is measured on, and x values of its own";
    kit::popover(ui, theme, pop, icons::MORE, "", tip, |ui| {
        ui.label("Measured on");
        let picked = kit::row(ui, |ui| {
            kit::choose(
                ui,
                theme,
                ("plot-axis", id.0),
                style.axis,
                &YAxis::ALL,
                &|o| o.label().to_owned(),
            )
        });
        if let Some(axis) = picked {
            let new = SeriesStyle {
                axis,
                ..style.clone()
            };
            send(out, id, spec.clone().with_style(k, new));
        }
        ui.label("Own x values (blank: the plot's)");
        kit::row(ui, |ui| {
            text(
                ui,
                theme,
                out,
                id,
                ("plot-own-x", &style.x, "the plot's x"),
                &|t| {
                    let new = SeriesStyle {
                        x: t.to_owned(),
                        ..style.clone()
                    };
                    spec.clone().with_style(k, new)
                },
            );
        });
    });
}

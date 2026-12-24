//! The Shape tab: the kind of shape and its corners or sides, its fill, outline, line width
//! and dashes, and the heads of a line. Each change is an edit of the whole shape, built
//! from the current one.

use eframe::egui::{self, Id, Ui};
use opencalc_core::document::{
    Arrowhead, Dash, RegionId, RegionKind, ShapeKind, ShapeSpec, MAX_RADIUS, MAX_SIDES, MAX_STROKE,
    MIN_SIDES,
};
use opencalc_core::edit::Edit;

use super::{kit, single};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::theme::Theme;

const LABEL_W: f32 = 50.0;

const KINDS: [ShapeKind; 6] = [
    ShapeKind::Rectangle,
    ShapeKind::Ellipse,
    ShapeKind::Triangle,
    ShapeKind::Diamond,
    ShapeKind::Polygon,
    ShapeKind::Line,
];

const DASHES: [Dash; 3] = [Dash::Solid, Dash::Dashed, Dash::Dotted];

/// The single selected shape region, if that is what is selected.
pub fn selected_shape(state: &AppState) -> Option<(RegionId, &ShapeSpec)> {
    single(state, |k| match k {
        RegionKind::Shape(spec) => Some(&**spec),
        _ => None,
    })
}

fn dash_label(d: Dash) -> &'static str {
    match d {
        Dash::Solid => "Solid",
        Dash::Dashed => "Dashed",
        Dash::Dotted => "Dotted",
    }
}

/// Send the new settings. `done` ends the undo step (a click or a finished drag); while a
/// value is still being dragged the edits merge.
fn send(out: &mut Vec<CanvasCmd>, id: RegionId, current: &ShapeSpec, next: ShapeSpec, done: bool) {
    if next != *current {
        out.push(CanvasCmd::Edit(Edit::SetShape {
            id,
            spec: Box::new(next),
        }));
    }
    if done {
        out.push(CanvasCmd::Seal);
    }
}

/// A dragged number: the new value when it changed, and whether the change is finished.
fn dragged(r: &egui::Response) -> Option<bool> {
    (r.changed() || r.drag_stopped() || r.lost_focus()).then(|| !r.dragged())
}

/// The kind of shape, and a rectangle's corner radius or a polygon's number of sides.
pub fn kind(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_shape(state) else {
        return;
    };
    let picked = kit::labelled(ui, theme, "Shape", LABEL_W, |ui| {
        kit::choose(ui, theme, "shape-kind", spec.kind, &KINDS, &|k| {
            k.label().to_owned()
        })
    });
    if let Some(kind) = picked {
        send(
            out,
            id,
            spec,
            ShapeSpec {
                kind,
                ..spec.clone()
            },
            true,
        );
    }
    let polygon = spec.kind == ShapeKind::Polygon;
    let label = if polygon { "Sides" } else { "Corners" };
    kit::labelled(ui, theme, label, LABEL_W, |ui| {
        let mut next = spec.clone();
        let r = if polygon {
            let drag = egui::DragValue::new(&mut next.sides).range(MIN_SIDES..=MAX_SIDES);
            kit::number(ui, theme, drag, "", ui.available_width() - 4.0)
        } else {
            ui.add_enabled_ui(spec.kind == ShapeKind::Rectangle, |ui| {
                let drag = egui::DragValue::new(&mut next.corner_radius)
                    .range(0.0..=MAX_RADIUS)
                    .speed(0.5)
                    .max_decimals(1);
                kit::number(ui, theme, drag, "px", ui.available_width() - 4.0)
            })
            .inner
            .on_disabled_hover_text("Only a rectangle has rounded corners")
        };
        if let Some(done) = dragged(&r) {
            send(out, id, spec, next, done);
        }
    });
}

/// Fill and outline colours, line width and dashes.
pub fn style(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_shape(state) else {
        return;
    };
    // The outline well leaves room for the line width after it; the fill well matches it,
    // so the two swatches line up, and the dash list below fills the row.
    let colour_w = ui.available_width() - 46.0 - 4.0 - 66.0 - 4.0;
    kit::row(ui, |ui| {
        kit::caption(ui, theme, "Fill", 46.0);
        let a = theme.accent.to_srgba_unmultiplied();
        let auto = [a[0], a[1], a[2], 48];
        // A line has no inside to fill.
        let picked = ui
            .add_enabled_ui(spec.kind != ShapeKind::Line, |ui| {
                let cid = Id::new(("shape-colour", id.0, "fill"));
                kit::colour(ui, theme, cid, spec.fill, auto, "No fill", colour_w)
            })
            .inner;
        if let Some(p) = picked {
            let next = ShapeSpec {
                fill: p.colour,
                ..spec.clone()
            };
            send(out, id, spec, next, p.done);
        }
    });
    kit::row(ui, |ui| {
        kit::caption(ui, theme, "Outline", 46.0);
        let auto = theme.text.to_srgba_unmultiplied();
        let cid = Id::new(("shape-colour", id.0, "stroke"));
        if let Some(p) = kit::colour(ui, theme, cid, spec.stroke, auto, "No outline", colour_w) {
            let next = ShapeSpec {
                stroke: p.colour,
                ..spec.clone()
            };
            send(out, id, spec, next, p.done);
        }
        let mut next = spec.clone();
        let drag = egui::DragValue::new(&mut next.stroke_width)
            .range(0.0..=MAX_STROKE)
            .speed(0.1)
            .max_decimals(1);
        let r = kit::number(ui, theme, drag, "px", 66.0).on_hover_text("Line width");
        if let Some(done) = dragged(&r) {
            send(out, id, spec, next, done);
        }
    });
    let picked = kit::labelled(ui, theme, "Line", 46.0, |ui| {
        kit::choose(ui, theme, "shape-dash", spec.dash, &DASHES, &|d| {
            dash_label(d).to_owned()
        })
    });
    if let Some(dash) = picked {
        send(
            out,
            id,
            spec,
            ShapeSpec {
                dash,
                ..spec.clone()
            },
            true,
        );
    }
}

/// The heads at each end of a line.
pub fn arrows(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_shape(state) else {
        return;
    };
    let line = spec.kind == ShapeKind::Line;
    for start in [true, false] {
        let current = if start {
            spec.arrow_start
        } else {
            spec.arrow_end
        };
        let label = if start { "Start" } else { "End" };
        let picked = kit::labelled(ui, theme, label, 40.0, |ui| {
            let r = ui.add_enabled_ui(line, |ui| {
                kit::choose(
                    ui,
                    theme,
                    ("shape-head", start),
                    current,
                    &Arrowhead::ALL,
                    &|a| a.label().to_owned(),
                )
            });
            r.response
                .on_disabled_hover_text("Only a line has arrowheads");
            r.inner
        });
        if let Some(head) = picked {
            let mut next = spec.clone();
            if start {
                next.arrow_start = head;
            } else {
                next.arrow_end = head;
            }
            send(out, id, spec, next, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::PaletteKey;
    use opencalc_core::document::Point;

    #[test]
    fn a_change_is_an_edit_and_a_seal_and_no_change_is_only_a_seal() {
        let mut state = AppState::with_sample(PaletteKey::Neutral);
        let i = state.active.unwrap();
        let id = state.sheets[i].add(RegionKind::shape(ShapeKind::Ellipse), Point::new(5.0, 5.0));
        let spec = ShapeSpec::of(ShapeKind::Ellipse);
        let wider = ShapeSpec {
            stroke_width: 6.0,
            ..spec.clone()
        };
        let mut out = Vec::new();
        send(&mut out, id, &spec, wider.clone(), true);
        send(&mut out, id, &spec, spec.clone(), true);
        send(&mut out, id, &spec, wider.clone(), false);
        assert_eq!(
            out,
            vec![
                CanvasCmd::Edit(Edit::SetShape {
                    id,
                    spec: Box::new(wider.clone())
                }),
                CanvasCmd::Seal,
                CanvasCmd::Seal,
                CanvasCmd::Edit(Edit::SetShape {
                    id,
                    spec: Box::new(wider)
                }),
            ],
            "a drag in progress sends edits without sealing"
        );
    }
}

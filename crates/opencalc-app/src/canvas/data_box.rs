//! A data box on the page: a label, and a box holding one piece of the document data.
//!
//! In Draft view the box is tinted, so it is plain which boxes write to the document data and
//! which are only text. A print draws the same box without the tint. The box edits the data in
//! place (see `overlay`), so what is typed shows wherever a field reads it.

use eframe::egui::{Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use opencalc_core::document::{DataBoxSpec, FontStyle, Property, Region};
use opencalc_core::edit::Edit;

use super::paint::{Place, PAD, TEXT_SIZE};
use super::text_style::{across, job_runs};
use super::Env;

/// The value box's rectangle within a block whose top left is `top_left` (screen), `width` wide
/// (screen) with a label column of `label` (screen) beside it.
pub(super) fn value_rect(top_left: Pos2, width: f32, label: f32, height: f32) -> Rect {
    let left = label.min(width - 20.0).max(0.0);
    Rect::from_min_size(
        top_left + Vec2::new(left, 0.0),
        Vec2::new(width - left, height),
    )
}

/// The document data this box shows, if there is some with a value.
fn value_of<'a>(env: &'a Env, spec: &DataBoxSpec) -> Option<&'a str> {
    env.properties
        .iter()
        .find(|p| p.name == spec.name)
        .map(|p| p.value.as_str())
        .filter(|v| !v.is_empty())
}

/// What a box with no value shows in Draft view, so it is not an unexplained empty box.
fn placeholder(spec: &DataBoxSpec) -> String {
    if spec.name.is_empty() {
        "(choose a name)".to_owned()
    } else {
        format!("{{{}}}", spec.name)
    }
}

/// The edit that sets the data called `name` to `value`, making it if it is not there.
pub(super) fn set_value(env: &Env, name: &str, value: String) -> Edit {
    let mut list = env.properties.to_vec();
    match list.iter_mut().find(|p| p.name == name) {
        Some(p) => p.value = value,
        None => list.push(Property::new(name, &value)),
    }
    Edit::SetProperties(list)
}

/// The value shown for editing: what the data holds (nothing, if it holds nothing).
pub(super) fn value_for_editing(env: &Env, spec: &DataBoxSpec) -> String {
    value_of(env, spec).map_or_else(String::new, str::to_owned)
}

/// Paint the box and its label, and give the block's size in document units. With
/// `skip_content` (it is being edited) the value is left to the editor.
pub(super) fn paint(
    painter: &Painter,
    env: &Env,
    r: &Region,
    spec: &DataBoxSpec,
    place: Place,
) -> Vec2 {
    let Place {
        top_left,
        zoom,
        skip_content,
    } = place;
    let theme = env.paper;
    let pad = PAD * zoom;
    let width = r.size.w * zoom;
    let label_w = spec.label_width * zoom;
    let value_w = value_rect(top_left, width, label_w, 0.0).width();
    let wrap = (value_w - 2.0 * pad).max(10.0);
    let (shown, colour) = match value_of(env, spec) {
        Some(v) => (v.to_owned(), theme.text),
        None if env.render => (String::new(), theme.text),
        None => (placeholder(spec), theme.text_disabled),
    };
    let value = super::text_style::lay_out(painter, r.style, zoom, wrap, |scale, width| {
        job_runs(
            &shown,
            r.style,
            &[],
            TEXT_SIZE * zoom * scale,
            zoom * scale,
            colour,
            width,
        )
    });
    let label = (!spec.label.is_empty()).then(|| {
        let style = FontStyle::default();
        super::text_style::lay_out(painter, style, zoom, (label_w - pad).max(10.0), |s, w| {
            job_runs(
                &spec.label,
                style,
                &[],
                TEXT_SIZE * zoom * s,
                zoom * s,
                theme.text,
                w,
            )
        })
    });
    let own = value
        .size()
        .y
        .max(label.as_ref().map_or(0.0, |l| l.size().y))
        + 2.0 * pad;
    let height = r.set_height().map_or(own, |set| (set * zoom).max(own));
    let down = (height - own) * r.style.valign.share();
    let frame = value_rect(top_left, width, label_w, height);
    if let Some(label) = label {
        painter.galley(top_left + Vec2::new(pad, pad + down), label, theme.text);
    }
    if !env.render {
        painter.rect_filled(frame, 0.0, theme.accent.gamma_multiply(0.10));
    }
    painter.rect_stroke(
        frame,
        0.0,
        Stroke::new((1.0 * zoom).max(0.75), theme.text),
        StrokeKind::Middle,
    );
    if !skip_content {
        let at = frame.min + Vec2::new(pad + across(r.style.align, wrap), pad + down);
        painter.galley(at, value, colour);
    }
    Vec2::new(r.size.w, height / zoom)
}

/// The in-place editor of a data box: the value box becomes a one-line text box, and what is
/// typed is the document data itself. Gives the editor's response and the edit its typing made;
/// `None` when the box is not connected to any data (there is nothing to type into).
pub(super) fn edit(
    ui: &mut eframe::egui::Ui,
    env: &Env,
    r: &Region,
    spec: &DataBoxSpec,
    screen: Rect,
    zoom: f32,
) -> Option<(eframe::egui::Response, Option<Edit>)> {
    use eframe::egui::{Color32, Id, Margin, TextEdit, UiBuilder};
    if spec.name.is_empty() {
        return None;
    }
    let pad = PAD * zoom;
    let frame = value_rect(
        screen.min,
        r.size.w * zoom,
        spec.label_width * zoom,
        screen.height().max(30.0 * zoom),
    );
    let mut buf = value_for_editing(env, spec);
    // Typed text is all shown on one line, whatever the box does at rest.
    let style = FontStyle {
        wrap: true,
        ..r.style
    };
    // Laid out as at rest: at the reference zoom and scaled (see `text_zoom`), so the value does
    // not move when editing starts or as the page is zoomed. One line, from the left: the text
    // box itself places it across and scrolls it.
    let one_line = FontStyle {
        align: opencalc_core::document::TextAlign::Left,
        ..style
    };
    let mut layouter = |ui: &eframe::egui::Ui, shown: &str, _wrap: f32| {
        let colour = ui.visuals().text_color();
        ui.fonts(|f| {
            crate::text_zoom::wrapped(f, zoom, f32::INFINITY, |s, w| {
                job_runs(
                    shown,
                    one_line,
                    &[],
                    TEXT_SIZE * zoom * s,
                    zoom * s,
                    colour,
                    w,
                )
            })
        })
    };
    // The text sits where it does at rest: lower in a taller box set to the middle or bottom.
    let line = layouter(ui, "", f32::INFINITY).size().y;
    let down = (frame.height() - line - 2.0 * pad).max(0.0) * r.style.valign.share();
    let mut room = frame.shrink(pad);
    room.min.y += down;
    let out = ui
        .scope_builder(UiBuilder::new().max_rect(room), |ui| {
            let v = ui.visuals_mut();
            v.override_text_color = Some(env.paper.text);
            v.extreme_bg_color = Color32::TRANSPARENT;
            v.selection.bg_fill = env.paper.selection.gamma_multiply(0.3);
            v.selection.stroke = Stroke::NONE;
            TextEdit::singleline(&mut buf)
                .id(Id::new(("region", r.id.0)))
                .font(super::text_style::font_id(TEXT_SIZE * zoom, style))
                .layouter(&mut layouter)
                .horizontal_align(super::text_style::halign(style.align))
                .frame(false)
                .margin(Margin::ZERO)
                .char_limit(opencalc_core::document::MAX_PROPERTY_CHARS)
                .desired_width(frame.width() - 2.0 * pad)
                .show(ui)
        })
        .inner;
    let response = out.response;
    let edit = response.changed().then(|| set_value(env, &spec.name, buf));
    Some((response, edit))
}

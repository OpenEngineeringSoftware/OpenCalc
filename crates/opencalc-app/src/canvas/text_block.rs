//! A text block: its text laid out in the block's width, in a block as tall as the text or of a
//! set height, with the text at the top, middle or bottom.

use eframe::egui::{Painter, Vec2};
use opencalc_core::document::{Region, VerticalAlign};

use super::paint::{Place, PAD, TEXT_SIZE};
use super::Env;

pub(super) fn paint(painter: &Painter, env: &Env, r: &Region, text: &str, place: Place) -> Vec2 {
    let theme = env.paper;
    let Place {
        top_left,
        zoom,
        skip_content,
    } = place;
    let pad = PAD * zoom;
    let (shown, colour) = if text.is_empty() {
        ("Text", theme.text_disabled)
    } else {
        (text, theme.text)
    };
    let wrap = (r.size.w * zoom - 2.0 * pad).max(10.0);
    // Fields show their values, except while the text is being typed.
    let fields = if skip_content {
        None
    } else {
        super::fields::resolve(env, r, shown)
    };
    let (shown, runs) = fields.as_ref().map_or((shown, r.runs.as_slice()), |f| {
        (f.text.as_str(), f.runs.as_slice())
    });
    let tinted: Vec<_> = fields.as_ref().map_or_else(Vec::new, |f| {
        f.marks
            .iter()
            .filter_map(|(a, b, m)| super::fields::tint(env, *m).map(|c| (*a, *b, c)))
            .collect()
    });
    let galley = super::text_style::lay_out(painter, r.style, wrap, |scale, width| {
        let size = TEXT_SIZE * zoom * scale;
        let mut job =
            super::text_style::job_runs(shown, r.style, runs, size, zoom * scale, colour, width);
        super::text_style::shade(&mut job, &tinted);
        job
    });
    let own = galley.size().y / zoom + 2.0 * PAD;
    let height = r.set_height().map_or(own, |set| set.max(own));
    if !skip_content {
        let spare = (height - own) * zoom;
        let down = match r.style.valign {
            VerticalAlign::Top => 0.0,
            VerticalAlign::Middle => spare / 2.0,
            VerticalAlign::Bottom => spare,
        };
        let at = top_left
            + Vec2::new(
                pad + super::text_style::across(r.style.align, wrap),
                pad + down,
            );
        painter.galley(at, galley.clone(), colour);
    }
    Vec2::new(r.size.w, height)
}

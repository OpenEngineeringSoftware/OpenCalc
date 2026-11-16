//! Fields in text: `{name}` drawn as the current value of the variable `name`.
//!
//! The text is saved exactly as typed. This builds what is *shown*: the text with each
//! field replaced by its value, the styling moved to match, and which stretches are
//! values (so Draft view can tint them and a recalled number is never mistaken for a
//! typed one). While the text is being edited the fields are shown as typed.

use eframe::egui::Color32;
use opencalc_core::document::{remap_runs, text_fields, Region, ResultFormat, Run};

use super::Env;
use crate::format::format_value_with;

/// What a stretch of shown text is, beyond plain text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// The current value of a variable.
    Value,
    /// A field with nothing to show: the name is not defined, or its block has an error.
    Missing,
}

/// A text region's shown text.
pub struct Shown {
    pub text: String,
    pub runs: Vec<Run>,
    /// Stretches of `text`, in characters, in order.
    pub marks: Vec<(usize, usize, Mark)>,
}

/// The shown form of `text`, or `None` when it holds no fields (the common case).
pub fn resolve(env: &Env, r: &Region, text: &str) -> Option<Shown> {
    let fields = text_fields(text);
    if fields.is_empty() {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut shown, mut spans, mut marks) = (String::new(), Vec::new(), Vec::new());
    let (mut at, mut len) = (0, 0);
    for f in &fields {
        let before: String = chars[at..f.start].iter().collect();
        len += before.chars().count();
        shown.push_str(&before);
        let value = env
            .output
            .defined
            .get(&f.name)
            .and_then(|id| env.output.values.get(id))
            .and_then(|v| v.as_ref().ok())
            .map(|v| {
                let format = ResultFormat::default()
                    .with_decimals(f.decimals)
                    .with_custom_unit(f.unit.clone())
                    .resolved(env.defaults);
                format_value_with(v, env.units, &format)
            });
        let (piece, mark) = match value {
            Some(v) => (v, Mark::Value),
            None => (chars[f.start..f.end].iter().collect(), Mark::Missing),
        };
        let n = piece.chars().count();
        marks.push((len, len + n, mark));
        spans.push((f.start, f.end, n));
        shown.push_str(&piece);
        len += n;
        at = f.end;
    }
    shown.extend(&chars[at..]);
    Some(Shown {
        runs: remap_runs(&r.runs, chars.len(), &spans),
        text: shown,
        marks,
    })
}

/// The tint behind a mark in Draft view; none in a print, where a value is just text.
pub fn tint(env: &Env, mark: Mark) -> Option<Color32> {
    if env.render {
        return None;
    }
    Some(match mark {
        Mark::Value => env.paper.accent.gamma_multiply(0.16),
        Mark::Missing => env.paper.warning.gamma_multiply(0.35),
    })
}

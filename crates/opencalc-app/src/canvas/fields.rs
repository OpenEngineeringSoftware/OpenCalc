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
        // Document data comes before a variable of the same name; a built-in before both.
        let own = env.properties.iter().find(|p| p.name == f.name);
        let value = builtin(env, r, &f.name).or_else(|| {
            if let Some(p) = own {
                return (!p.value.is_empty()).then(|| p.value.clone());
            }
            let v = env.output.values.get(env.output.defined.get(&f.name)?)?;
            // A piece of text (a revision, a project number) is shown as it is, without quotes.
            if let Ok(opencalc_core::value::Value::Text(text)) = v {
                return Some(text.clone());
            }
            let format = ResultFormat::default()
                .with_decimals(f.decimals)
                .with_custom_unit(f.unit.clone())
                .resolved(env.defaults);
            Some(format_value_with(v.as_ref().ok()?, env.units, &format))
        });
        let (piece, mark) = match value {
            Some(v) => (v, Mark::Value),
            // Data not filled in yet is blank in a print and shown as typed, flagged, in Draft.
            None if own.is_some() && env.render => (String::new(), Mark::Value),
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

/// If `text` is nothing but one field with no format, naming a piece of document data, the
/// place of that piece in `env.properties`. Such a block is a box for the data.
pub fn sole_data_field(env: &Env, text: &str) -> Option<usize> {
    let fields = text_fields(text);
    let [f] = fields.as_slice() else {
        return None;
    };
    let whole = f.start == 0 && f.end == text.chars().count();
    let plain = f.decimals.is_none() && f.unit.is_none();
    (whole && plain)
        .then(|| env.properties.iter().position(|p| p.name == f.name))
        .flatten()
}

/// Runs that give all of `shown` the style of the first stretch of `runs`.
pub fn whole_run(runs: &[Run], shown: &str) -> Vec<Run> {
    let len = shown.chars().count() as u32;
    match runs.first() {
        Some(first) if len > 0 => vec![Run {
            len,
            style: first.style,
        }],
        _ => Vec::new(),
    }
}

/// The value of a built-in field (`page`, `pages`, `title`), if `name` is one. A block on a
/// master is on the page the master is being painted on; any other block is on the page
/// its top is on.
fn builtin(env: &Env, r: &Region, name: &str) -> Option<String> {
    let pages = env.page_count.get().max(1);
    match name {
        "page" => {
            let page = env
                .on_page
                .get()
                .unwrap_or_else(|| opencalc_core::document::page_of(&env.page, r.pos.y, pages) + 1);
            Some(page.to_string())
        }
        "pages" => Some(pages.to_string()),
        "title" => Some(env.title.to_owned()),
        _ => None,
    }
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

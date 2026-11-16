//! Fields in text: `{name}` shows the current value of the variable `name`, and
//! `{name:2}` or `{name:kW}` or `{name:2,kW}` say how many decimals or which unit.
//!
//! A field is only text until it is drawn: the saved worksheet holds exactly what was
//! typed, so a field can be edited like any other characters and nothing can go stale.
//! A brace that does not make a field (`{ }`, `{1+2}`, a lone `{`) stays as typed.

/// The most decimals a field may ask for (the same as a result's).
const MAX_DECIMALS: u8 = 15;
/// The longest unit a field may name.
const MAX_UNIT_CHARS: usize = 64;

/// The names a field has a value for without any block defining them: the page the text is
/// on, how many pages there are, and the worksheet's title. They win over a variable of the
/// same name.
pub const BUILTIN_FIELDS: [&str; 3] = ["page", "pages", "title"];

/// One field found in a text, by character position (`start` is the `{`, `end` is just
/// after the `}`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub start: usize,
    pub end: usize,
    pub name: String,
    pub decimals: Option<u8>,
    /// A unit to show the value in, such as `kW` or `N/mm^2`.
    pub unit: Option<String>,
}

/// Whether `name` can be the name in a field: letters, digits and underscores, starting with
/// a letter or an underscore.
pub fn is_field_name(name: &str) -> bool {
    name.chars().next().is_some_and(starts_name) && name.chars().all(in_name)
}

fn starts_name(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// What follows the colon: parts separated by commas, each a whole number (decimals) or a
/// unit. `None` when it is not a valid format, so the braces stay as text.
fn format_of(spec: &str) -> Option<(Option<u8>, Option<String>)> {
    let (mut decimals, mut unit) = (None, None);
    for part in spec.split(',').map(str::trim) {
        if part.is_empty() {
            return None;
        }
        if part.chars().all(|c| c.is_ascii_digit()) {
            let n: u8 = part.parse().ok().filter(|n| *n <= MAX_DECIMALS)?;
            decimals.replace(n).map_or(Some(()), |_| None)?;
        } else if part.chars().count() <= MAX_UNIT_CHARS && !part.contains(['{', '}']) {
            unit.replace(part.to_owned()).map_or(Some(()), |_| None)?;
        } else {
            return None;
        }
    }
    Some((decimals, unit))
}

/// The fields in `text`, in order.
pub fn fields(text: &str) -> Vec<Field> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '{' {
            i += 1;
            continue;
        }
        let Some(close) = chars[i + 1..]
            .iter()
            .position(|c| *c == '}')
            .map(|p| i + 1 + p)
        else {
            break;
        };
        let inner: String = chars[i + 1..close].iter().collect();
        let (name, spec) = match inner.split_once(':') {
            Some((n, s)) => (n, Some(s)),
            None => (inner.as_str(), None),
        };
        let name = name.trim();
        let valid = name.chars().next().is_some_and(starts_name) && name.chars().all(in_name);
        let format = match spec {
            Some(s) => format_of(s),
            None => Some((None, None)),
        };
        match (valid, format) {
            (true, Some((decimals, unit))) => {
                out.push(Field {
                    start: i,
                    end: close + 1,
                    name: name.to_owned(),
                    decimals,
                    unit,
                });
                i = close + 1;
            }
            _ => i += 1,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Field {
        let f = fields(text);
        assert_eq!(f.len(), 1, "{text:?}");
        f.into_iter().next().unwrap()
    }

    #[test]
    fn a_name_in_braces_is_a_field_with_its_place() {
        let f = one("Heat is {Q_heat} kW.");
        assert_eq!((f.start, f.end, f.name.as_str()), (8, 16, "Q_heat"));
        assert_eq!((f.decimals, f.unit), (None, None));
    }

    #[test]
    fn positions_count_characters_not_bytes() {
        let f = one("ΔT: {ΔT_JT}");
        assert_eq!((f.start, f.end, f.name.as_str()), (4, 11, "ΔT_JT"));
    }

    #[test]
    fn a_format_gives_decimals_and_or_a_unit() {
        assert_eq!(one("{a:3}").decimals, Some(3));
        assert_eq!(one("{a:kW}").unit.as_deref(), Some("kW"));
        let f = one("{a: 2, kJ/kg }");
        assert_eq!((f.decimals, f.unit.as_deref()), (Some(2), Some("kJ/kg")));
    }

    #[test]
    fn anything_else_in_braces_stays_text() {
        for text in [
            "{}", "{ }", "{1+2}", "{a b}", "{a", "a}", "{a:}", "{a:2,3}", "{a:16}", "{a:kW,m}",
            "{9a}", "{{",
        ] {
            assert!(fields(text).is_empty(), "{text:?}");
        }
    }

    #[test]
    fn a_stray_brace_does_not_hide_a_field_after_it() {
        let f = fields("{ x {y} {z:1}");
        let names: Vec<&str> = f.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["y", "z"]);
    }

    #[test]
    fn several_fields_are_found_in_order() {
        let f = fields("{a}{b} {c}");
        assert_eq!(f.iter().map(|f| f.start).collect::<Vec<_>>(), [0, 3, 7]);
    }
}

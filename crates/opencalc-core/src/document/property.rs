//! Document data: named pieces of text that describe the document, such as the project
//! number, the revision and who checked it. They are kept in the worksheet, shown in a form,
//! and read anywhere in text with a field: `{rev}`. A page master's banner and footer read
//! them, so a revision is typed once.

use serde::{Deserialize, Serialize};

use super::field::{is_field_name, BUILTIN_FIELDS};

/// The most pieces of document data a worksheet may have.
pub const MAX_PROPERTIES: usize = 64;
/// The longest a piece of document data is, in characters.
pub const MAX_PROPERTY_CHARS: usize = 256;

/// One named piece of document data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Property {
    /// What a field calls it: letters, digits and underscores, starting with a letter or an
    /// underscore (`doc_no`).
    pub name: String,
    #[serde(default)]
    pub value: String,
}

impl Property {
    pub fn new(name: &str, value: &str) -> Property {
        Property {
            name: name.to_owned(),
            value: clean_value(value),
        }
    }

    /// The name as a person would write it: `doc_no` as "Doc no".
    pub fn label(&self) -> String {
        let spaced = self.name.replace('_', " ");
        let mut chars = spaced.trim().chars();
        chars.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(chars).collect()
        })
    }
}

/// A value on one line, at most [`MAX_PROPERTY_CHARS`] characters.
pub fn clean_value(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_PROPERTY_CHARS)
        .collect()
}

/// Why a list of document data is not allowed, if it is not.
pub fn problem(list: &[Property]) -> Option<String> {
    if list.len() > MAX_PROPERTIES {
        return Some(format!("at most {MAX_PROPERTIES} pieces of document data"));
    }
    for (n, p) in list.iter().enumerate() {
        if !is_field_name(&p.name) {
            return Some(format!(
                "'{}' cannot be used as a name: use letters, digits and underscores",
                p.name
            ));
        }
        if BUILTIN_FIELDS.contains(&p.name.as_str()) {
            return Some(format!(
                "'{}' is already the page number or the title",
                p.name
            ));
        }
        if list[..n].iter().any(|q| q.name == p.name) {
            return Some(format!("'{}' is used twice", p.name));
        }
    }
    None
}

/// The pieces of data a new calculation note starts with: the usual title block.
pub fn title_block() -> Vec<Property> {
    [
        "project_no",
        "project_name",
        "doc_no",
        "doc_title",
        "rev",
        "prepared_by",
        "checked_by",
        "date_issued",
    ]
    .iter()
    .map(|name| Property::new(name, ""))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_the_name_written_out() {
        assert_eq!(Property::new("doc_no", "").label(), "Doc no");
        assert_eq!(Property::new("rev", "").label(), "Rev");
        assert_eq!(Property::new("_x", "").label(), "X");
    }

    #[test]
    fn a_value_is_one_line_and_not_too_long() {
        assert_eq!(Property::new("a", "x\ny\tz").value, "x y z");
        assert_eq!(
            clean_value(&"é".repeat(400)).chars().count(),
            MAX_PROPERTY_CHARS
        );
    }

    #[test]
    fn names_must_be_field_names_and_unique_and_not_built_in() {
        let ok = vec![Property::new("rev", "P01"), Property::new("doc_no", "1")];
        assert_eq!(problem(&ok), None);
        for bad in ["", "a b", "9x", "page", "title", "a-b"] {
            assert!(problem(&[Property::new(bad, "")]).is_some(), "{bad:?}");
        }
        assert!(problem(&[Property::new("a", ""), Property::new("a", "")]).is_some());
        let many: Vec<Property> = (0..65)
            .map(|n| Property::new(&format!("p{n}"), ""))
            .collect();
        assert!(problem(&many).is_some());
        assert_eq!(problem(&title_block()), None);
    }
}

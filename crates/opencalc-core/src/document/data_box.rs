//! A data box: a block that shows one piece of the document data (the revision, the project
//! number) in a box, with a label beside it, and is where that data is typed. It is its own
//! kind of block, not a text block with a field in it, so it is plain to see which boxes write
//! to the document data and which are only text.

use serde::{Deserialize, Serialize};

use super::field::{is_field_name, BUILTIN_FIELDS};

/// The longest a data box's label is, in characters.
pub const MAX_DATA_LABEL_CHARS: usize = 120;
/// The widest and narrowest a label's column may be, in document units.
pub const LABEL_WIDTH_RANGE: (f32, f32) = (0.0, 600.0);

/// What a data box shows and edits.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataBoxSpec {
    /// The piece of document data (see `Property`) this box shows and edits. Typing in a
    /// box whose name is not in the document data makes it. Blank: not connected yet.
    pub name: String,
    /// The words beside the box ("Project No."); blank for no label.
    pub label: String,
    /// How wide the label's column is, in document units.
    pub label_width: f32,
}

impl Default for DataBoxSpec {
    fn default() -> DataBoxSpec {
        DataBoxSpec {
            name: String::new(),
            label: String::new(),
            label_width: 110.0,
        }
    }
}

impl DataBoxSpec {
    /// A box for `name`, labelled with the name written out ("Doc no").
    pub fn for_name(name: &str) -> DataBoxSpec {
        let label = super::Property::new(name, "").label();
        DataBoxSpec {
            name: name.to_owned(),
            label,
            ..DataBoxSpec::default()
        }
    }

    /// Whether the name could be a piece of document data (blank is allowed: not connected).
    pub fn name_is_usable(name: &str) -> bool {
        name.is_empty() || (is_field_name(name) && !BUILTIN_FIELDS.contains(&name))
    }

    pub fn is_valid(&self) -> bool {
        Self::name_is_usable(&self.name)
            && self.label.chars().count() <= MAX_DATA_LABEL_CHARS
            && self.label_width.is_finite()
            && (LABEL_WIDTH_RANGE.0..=LABEL_WIDTH_RANGE.1).contains(&self.label_width)
    }

    /// This spec with anything out of range brought in: an unusable name is disconnected.
    pub fn repaired(self) -> DataBoxSpec {
        let width = if self.label_width.is_finite() {
            self.label_width
                .clamp(LABEL_WIDTH_RANGE.0, LABEL_WIDTH_RANGE.1)
        } else {
            DataBoxSpec::default().label_width
        };
        DataBoxSpec {
            name: if Self::name_is_usable(&self.name) {
                self.name
            } else {
                String::new()
            },
            label: super::clean_property_value(&self.label)
                .chars()
                .take(MAX_DATA_LABEL_CHARS)
                .collect(),
            label_width: width,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_for_a_name_is_labelled_with_it_written_out() {
        let spec = DataBoxSpec::for_name("project_no");
        assert_eq!(
            (spec.name.as_str(), spec.label.as_str()),
            ("project_no", "Project no")
        );
        assert!(spec.is_valid());
    }

    #[test]
    fn names_must_be_usable_or_blank_and_a_bad_spec_is_repaired() {
        for name in ["", "rev", "_x", "doc_no"] {
            assert!(DataBoxSpec::name_is_usable(name), "{name:?}");
        }
        for name in ["a b", "9x", "page", "pages", "title", "a-b"] {
            assert!(!DataBoxSpec::name_is_usable(name), "{name:?}");
        }
        let bad = DataBoxSpec {
            name: "page".into(),
            label: "x\ny".into(),
            label_width: f32::NAN,
        };
        assert!(!bad.is_valid());
        let fixed = bad.repaired();
        assert!(fixed.is_valid());
        assert_eq!((fixed.name.as_str(), fixed.label.as_str()), ("", "x y"));
    }
}

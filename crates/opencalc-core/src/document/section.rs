//! Sections: named runs of pages.
//!
//! A section starts at a page and runs to the page before the next section, or to the
//! end. The pages before the first break belong to the worksheet itself (no name, the
//! worksheet's own header and footer). A section may carry its own header and footer,
//! and its name is available in them as `{section}`. Sections are display only: they
//! move no region and change no result.

use serde::{Deserialize, Serialize};

use super::header::{HeaderFooter, PageText};

/// The most section breaks one worksheet may have.
pub const MAX_SECTIONS: usize = 64;
/// The longest section name, in characters.
pub const MAX_SECTION_NAME: usize = 60;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Section {
    /// Shown on the page view and as `{section}` in headers and footers.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The page this section starts on, counting from 0. Never 0: page 0 starts the
    /// worksheet.
    pub start_page: usize,
    /// This section's own header and footer. `None` uses the worksheet's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<HeaderFooter>,
    /// Where the break is on the page above it: the distance down from that page's top
    /// margin, in document units. The blue line is drawn there. `None`: at the foot of
    /// the page's text area.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<f32>,
}

/// The furthest down a break may be put: well past any page.
pub const MAX_AT: f32 = 1.0e6;

/// A break position made safe: finite, and not above the top margin.
pub fn clean_at(at: Option<f32>) -> Option<f32> {
    at.filter(|v| v.is_finite()).map(|v| v.clamp(0.0, MAX_AT))
}

impl Section {
    pub fn new(name: &str, start_page: usize) -> Section {
        Section {
            name: name.to_owned(),
            start_page,
            headers: None,
            at: None,
        }
    }
}

/// The section breaks in order, with names and header text cut to length and control
/// characters removed, page 0 and repeated start pages dropped, and the count capped.
pub fn sanitised(sections: &[Section]) -> Vec<Section> {
    let mut out: Vec<Section> = sections
        .iter()
        .filter(|s| s.start_page > 0)
        .map(|s| Section {
            name: s
                .name
                .chars()
                .filter(|c| !c.is_control())
                .take(MAX_SECTION_NAME)
                .collect(),
            start_page: s.start_page,
            headers: s.headers.as_ref().map(HeaderFooter::sanitised),
            at: clean_at(s.at),
        })
        .collect();
    out.sort_by_key(|s| s.start_page);
    out.dedup_by_key(|s| s.start_page);
    out.truncate(MAX_SECTIONS);
    out
}

/// The section that page `k` (from 0) belongs to, or `None` before the first break.
pub fn section_at(sections: &[Section], k: usize) -> Option<&Section> {
    sections.iter().rev().find(|s| s.start_page <= k)
}

/// What to print on page `k`: the header, the footer and the section name (empty
/// before the first break). A section's own header and footer apply from its start,
/// and "different first page" refers to the first page of that section.
pub fn page_text<'a>(
    base: &'a HeaderFooter,
    sections: &'a [Section],
    k: usize,
) -> (&'a PageText, &'a PageText, &'a str) {
    match section_at(sections, k) {
        Some(s) => {
            let (header, footer) = s
                .headers
                .as_ref()
                .unwrap_or(base)
                .for_page(k - s.start_page);
            (header, footer, &s.name)
        }
        None => {
            let (header, footer) = base.for_page(k);
            (header, footer, "")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(text: &str) -> HeaderFooter {
        HeaderFooter {
            header: PageText {
                left: text.into(),
                ..PageText::default()
            },
            ..HeaderFooter::default()
        }
    }

    #[test]
    fn breaks_are_sorted_unique_and_never_at_page_zero() {
        let messy = [
            Section::new("c", 5),
            Section::new("zero", 0),
            Section::new("a", 2),
            Section::new("dup", 2),
        ];
        let clean = sanitised(&messy);
        let starts: Vec<usize> = clean.iter().map(|s| s.start_page).collect();
        assert_eq!(starts, [2, 5]);
        assert_eq!(clean[0].name, "a", "the first of equal pages is kept");
    }

    #[test]
    fn names_are_cut_and_cleaned_and_the_count_is_capped() {
        let long = "x".repeat(MAX_SECTION_NAME + 20);
        let s = sanitised(&[Section::new(&format!("a\nb{long}"), 1)]);
        assert_eq!(s[0].name.chars().count(), MAX_SECTION_NAME);
        assert!(!s[0].name.contains('\n'));
        let many: Vec<Section> = (1..=MAX_SECTIONS + 10)
            .map(|n| Section::new("", n))
            .collect();
        assert_eq!(sanitised(&many).len(), MAX_SECTIONS);
    }

    #[test]
    fn a_page_belongs_to_the_last_break_at_or_before_it() {
        let s = [Section::new("A", 2), Section::new("B", 4)];
        assert!(section_at(&s, 0).is_none());
        assert!(section_at(&s, 1).is_none());
        assert_eq!(section_at(&s, 2).unwrap().name, "A");
        assert_eq!(section_at(&s, 3).unwrap().name, "A");
        assert_eq!(section_at(&s, 9).unwrap().name, "B");
    }

    #[test]
    fn a_section_uses_its_own_header_or_falls_back_to_the_worksheet() {
        let base = own("base");
        let mut with = Section::new("App", 2);
        with.headers = Some(own("appendix"));
        let s = [with, Section::new("Plain", 4)];
        assert_eq!(page_text(&base, &s, 1).0.left, "base");
        assert_eq!(page_text(&base, &s, 2).0.left, "appendix");
        assert_eq!(page_text(&base, &s, 3).2, "App");
        assert_eq!(page_text(&base, &s, 4).0.left, "base", "no override");
        assert_eq!(page_text(&base, &s, 4).2, "Plain");
    }

    #[test]
    fn different_first_page_means_the_first_page_of_the_section() {
        let mut h = own("later");
        h.different_first = true;
        h.first_header.left = "first".into();
        let mut s = Section::new("S", 3);
        s.headers = Some(h);
        let base = HeaderFooter::default();
        let list = [s];
        assert_eq!(page_text(&base, &list, 3).0.left, "first");
        assert_eq!(page_text(&base, &list, 4).0.left, "later");
    }
}

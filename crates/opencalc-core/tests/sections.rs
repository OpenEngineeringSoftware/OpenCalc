//! Section breaks: edits, undo, saving, and that no result depends on them.

use opencalc_core::document::{HeaderFooter, PageText, Section, Worksheet};
use opencalc_core::edit::{Edit, History};
use opencalc_core::persist::{load_bytes, save_bytes};

fn appendix() -> Section {
    Section {
        name: "Appendix".into(),
        start_page: 2,
        headers: Some(HeaderFooter {
            header: PageText {
                left: "{section}".into(),
                ..PageText::default()
            },
            ..HeaderFooter::default()
        }),
    }
}

#[test]
fn a_break_is_one_undo_step_and_changes_no_result() {
    let mut w = Worksheet::new("t");
    let mut h = History::default();
    let e = w.eval_revision();
    h.apply(&mut w, Edit::SetSections(vec![appendix()]))
        .unwrap();
    assert_eq!(w.sections().len(), 1);
    assert_eq!(w.eval_revision(), e);
    assert!(h.undo(&mut w).unwrap());
    assert!(w.sections().is_empty());
    assert!(h.redo(&mut w).unwrap());
    assert_eq!(w.sections()[0].name, "Appendix");
}

#[test]
fn the_list_is_cleaned_on_the_way_in() {
    let mut w = Worksheet::new("t");
    w.apply(Edit::SetSections(vec![
        Section::new("late", 7),
        Section::new("zero", 0),
        Section::new("early", 3),
    ]))
    .unwrap();
    let starts: Vec<usize> = w.sections().iter().map(|s| s.start_page).collect();
    assert_eq!(starts, [3, 7]);
}

#[test]
fn breaks_are_saved_and_none_adds_nothing_to_the_file() {
    let mut w = Worksheet::new("t");
    let plain = save_bytes(&w).unwrap();
    w.apply(Edit::SetSections(vec![appendix()])).unwrap();
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.sections(), w.sections());
    w.apply(Edit::SetSections(Vec::new())).unwrap();
    assert_eq!(
        save_bytes(&w).unwrap(),
        plain,
        "no breaks, no trace in the file"
    );
}

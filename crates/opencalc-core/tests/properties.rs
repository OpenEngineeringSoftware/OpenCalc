//! Document data: named text kept in the worksheet that fields read.

use opencalc_core::check::check;
use opencalc_core::document::{title_block, Point, Property, RegionKind, Worksheet};
use opencalc_core::edit::{Edit, EditError, History};
use opencalc_core::persist::{load_bytes, save_bytes};

fn props(pairs: &[(&str, &str)]) -> Vec<Property> {
    pairs.iter().map(|(n, v)| Property::new(n, v)).collect()
}

#[test]
fn document_data_is_set_read_saved_and_undone() {
    let mut w = Worksheet::new("t");
    let mut h = History::default();
    h.apply(
        &mut w,
        Edit::SetProperties(props(&[("rev", "P01"), ("doc_no", "X-1")])),
    )
    .unwrap();
    assert_eq!(w.property("rev"), Some("P01"));
    assert_eq!(w.property("nothing"), None);
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back, w);
    assert_eq!(back.properties().len(), 2);
    assert!(h.undo(&mut w).unwrap());
    assert!(w.properties().is_empty());
    assert!(h.redo(&mut w).unwrap());
    assert_eq!(w.property("doc_no"), Some("X-1"));
}

#[test]
fn typing_in_a_value_is_one_undo_step_until_sealed() {
    let mut w = Worksheet::new("t");
    let mut h = History::default();
    for typed in ["P", "P0", "P01"] {
        h.apply(&mut w, Edit::SetProperties(props(&[("rev", typed)])))
            .unwrap();
    }
    h.seal();
    h.apply(&mut w, Edit::SetProperties(props(&[("rev", "P02")])))
        .unwrap();
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(w.property("rev"), Some("P01"));
    assert!(h.undo(&mut w).unwrap());
    assert!(w.properties().is_empty());
}

#[test]
fn bad_names_and_repeats_are_refused_and_change_nothing() {
    let mut w = Worksheet::new("t");
    w.apply(Edit::SetProperties(props(&[("rev", "P01")])))
        .unwrap();
    for bad in [
        props(&[("a b", "")]),
        props(&[("rev", ""), ("rev", "")]),
        props(&[("page", "")]),
        props(&[("title", "")]),
    ] {
        assert!(matches!(
            w.apply(Edit::SetProperties(bad)),
            Err(EditError::BadProperties(_))
        ));
    }
    assert_eq!(w.property("rev"), Some("P01"));
}

#[test]
fn a_field_naming_document_data_is_not_a_problem_and_a_missing_one_is() {
    let mut w = Worksheet::new("t");
    w.apply(Edit::SetProperties(title_block())).unwrap();
    let t = w.new_region(
        RegionKind::Text {
            text: "Rev {rev}, {nothing}".into(),
        },
        Point::default(),
    );
    w.apply(Edit::InsertRegions {
        regions: vec![(0, t)],
    })
    .unwrap();
    let found = check(&w);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].message.contains("'nothing'"));
}

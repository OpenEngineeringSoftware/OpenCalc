//! The worksheet's default result format: an edit, undone as one step, saved only when set,
//! and kept to the notation and decimals.

use opencalc_core::document::{Notation, ResultFormat, Worksheet};
use opencalc_core::edit::{Edit, History};
use opencalc_core::persist::{load_bytes, save_bytes};

#[test]
fn the_default_is_an_edit_with_an_undo_and_changes_no_result() {
    let mut w = Worksheet::new("t");
    let eval = w.eval_revision();
    let mut h = History::default();
    let f = ResultFormat::new(Notation::Engineering, Some(2));
    h.apply(&mut w, Edit::SetResultDefaults(f.clone())).unwrap();
    assert_eq!(w.result_defaults(), &f);
    assert_eq!(w.eval_revision(), eval, "display only");
    assert!(h.undo(&mut w).unwrap());
    assert!(w.result_defaults().is_default());
    assert!(h.redo(&mut w).unwrap());
    assert_eq!(w.result_defaults(), &f);
}

#[test]
fn a_run_of_changes_is_one_undo_step() {
    let mut w = Worksheet::new("t");
    let mut h = History::default();
    for n in 1..=5 {
        let f = ResultFormat::default().with_decimals(Some(n));
        h.apply(&mut w, Edit::SetResultDefaults(f)).unwrap();
    }
    assert_eq!(w.result_defaults().decimals(), Some(5));
    h.undo(&mut w).unwrap();
    assert!(w.result_defaults().is_default());
}

#[test]
fn a_unit_is_not_kept_in_a_worksheet_default() {
    let mut w = Worksheet::new("t");
    let with_unit =
        ResultFormat::new(Notation::Scientific, Some(3)).with_custom_unit(Some("kPa".into()));
    w.apply(Edit::SetResultDefaults(with_unit)).unwrap();
    assert_eq!(w.result_defaults().custom_unit(), None);
    assert_eq!(w.result_defaults().notation(), Notation::Scientific);
}

#[test]
fn it_is_saved_when_set_and_a_plain_worksheet_adds_nothing_to_the_file() {
    let mut w = Worksheet::new("t");
    let plain = save_bytes(&w).unwrap();
    w.apply(Edit::SetResultDefaults(ResultFormat::new(
        Notation::Scientific,
        Some(4),
    )))
    .unwrap();
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.result_defaults(), w.result_defaults());
    w.apply(Edit::SetResultDefaults(ResultFormat::default()))
        .unwrap();
    assert_eq!(save_bytes(&w).unwrap(), plain);
}

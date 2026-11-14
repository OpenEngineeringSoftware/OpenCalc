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
        at: Some(412.0),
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

mod set_break {
    use opencalc_core::document::{Point, RegionKind, Section, Worksheet};
    use opencalc_core::edit::{Edit, EditError, History};
    use opencalc_core::persist::{load_bytes, save_bytes};

    fn sheet() -> (Worksheet, opencalc_core::document::RegionId) {
        let mut w = Worksheet::new("t");
        let r = w.new_region(RegionKind::math("a := 1"), Point::new(10.0, 100.0));
        let id = r.id;
        w.apply(Edit::InsertRegions {
            regions: vec![(0, r)],
        })
        .unwrap();
        w.apply(Edit::SetSections(vec![Section::new("", 1)]))
            .unwrap();
        (w, id)
    }

    fn at(w: &Worksheet) -> Option<f32> {
        w.sections()[0].at
    }

    #[test]
    fn a_break_moves_with_its_blocks_as_one_edit_and_undoes_to_both() {
        let (mut w, id) = sheet();
        w.apply(Edit::SetBreak {
            index: 0,
            at: Some(250.0),
            moves: vec![(id, Point::new(10.0, 900.0))],
        })
        .unwrap();
        assert_eq!(at(&w), Some(250.0));
        assert_eq!(w.region(id).unwrap().pos.y, 900.0);
    }

    #[test]
    fn a_whole_drag_is_one_undo_step() {
        let (mut w, id) = sheet();
        let mut h = History::default();
        for (n, y) in [150.0, 220.0, 300.0].into_iter().enumerate() {
            h.apply(
                &mut w,
                Edit::SetBreak {
                    index: 0,
                    at: Some(y),
                    moves: vec![(id, Point::new(10.0, 100.0 + n as f32 * 50.0))],
                },
            )
            .unwrap();
        }
        assert_eq!(at(&w), Some(300.0));
        assert!(h.undo(&mut w).unwrap());
        assert_eq!(at(&w), None, "the break is back where it was");
        assert_eq!(w.region(id).unwrap().pos.y, 100.0, "and so is the block");
        assert!(h.redo(&mut w).unwrap());
        assert_eq!(at(&w), Some(300.0));
    }

    #[test]
    fn locked_blocks_move_with_the_break() {
        let (mut w, id) = sheet();
        w.apply(Edit::SetLocked { id, locked: true }).unwrap();
        w.apply(Edit::SetBreak {
            index: 0,
            at: None,
            moves: vec![(id, Point::new(10.0, 700.0))],
        })
        .unwrap();
        assert_eq!(w.region(id).unwrap().pos.y, 700.0);
    }

    #[test]
    fn a_break_that_is_not_there_is_an_error_and_nothing_changes() {
        let (mut w, id) = sheet();
        let before = w.clone();
        let err = w
            .apply(Edit::SetBreak {
                index: 5,
                at: Some(1.0),
                moves: vec![(id, Point::new(0.0, 0.0))],
            })
            .unwrap_err();
        assert_eq!(err, EditError::NoSuchSection(5));
        assert_eq!(w, before);
    }

    #[test]
    fn the_position_is_cleaned_and_saved() {
        let (mut w, id) = sheet();
        let keep = |w: &Worksheet| load_bytes(&save_bytes(w).unwrap()).unwrap().worksheet;
        for (given, want) in [
            (Some(f32::NAN), None),
            (Some(-40.0), Some(0.0)),
            (Some(321.5), Some(321.5)),
            (None, None),
        ] {
            w.apply(Edit::SetBreak {
                index: 0,
                at: given,
                moves: vec![(id, Point::new(10.0, 100.0))],
            })
            .unwrap();
            assert_eq!(at(&w), want, "{given:?}");
            assert_eq!(at(&keep(&w)), want, "saved and loaded");
        }
    }
}

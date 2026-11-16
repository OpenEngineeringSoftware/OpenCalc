//! Styled stretches in text regions: they follow edits, undo exactly, and save.

use opencalc_core::document::{Point, RegionId, RegionKind, Run, RunStyle, Worksheet};
use opencalc_core::edit::{Edit, History};
use opencalc_core::persist::{load_bytes, save_bytes};

fn bold(len: u32) -> Run {
    Run {
        len,
        style: RunStyle {
            bold: true,
            ..RunStyle::default()
        },
    }
}

fn sheet(text: &str) -> (Worksheet, RegionId) {
    let mut w = Worksheet::new("t");
    let r = w.new_region(RegionKind::Text { text: text.into() }, Point::default());
    let id = r.id;
    w.apply(Edit::InsertRegions {
        regions: vec![(0, r)],
    })
    .unwrap();
    (w, id)
}

fn runs(w: &Worksheet, id: RegionId) -> Vec<Run> {
    w.region(id).unwrap().runs.clone()
}

#[test]
fn runs_are_set_cut_to_the_text_and_undone() {
    let (mut w, id) = sheet("hello world");
    let mut h = History::default();
    h.apply(
        &mut w,
        Edit::SetRuns {
            id,
            runs: vec![bold(5), bold(500)],
        },
    )
    .unwrap();
    assert_eq!(runs(&w, id), [bold(11)]);
    assert!(h.undo(&mut w).unwrap());
    assert!(runs(&w, id).is_empty());
}

#[test]
fn editing_the_text_keeps_the_styling_with_its_words_and_undoes_exactly() {
    let (mut w, id) = sheet("hello world");
    w.apply(Edit::SetRuns {
        id,
        runs: vec![bold(5)],
    })
    .unwrap();
    let mut h = History::default();
    // type before "world": the bold "hello" is untouched
    h.apply(
        &mut w,
        Edit::SetText {
            id,
            text: "hello big world".into(),
        },
    )
    .unwrap();
    assert_eq!(runs(&w, id), [bold(5)]);
    // delete the first three letters: the bold part shrinks
    h.seal();
    h.apply(
        &mut w,
        Edit::SetText {
            id,
            text: "lo big world".into(),
        },
    )
    .unwrap();
    assert_eq!(runs(&w, id), [bold(2)]);
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(
        runs(&w, id),
        [bold(5)],
        "undo brings the styling back exactly"
    );
    assert!(h.redo(&mut w).unwrap());
    assert_eq!(runs(&w, id), [bold(2)]);
}

#[test]
fn find_and_replace_style_edits_do_not_misplace_styling() {
    let (mut w, id) = sheet("aa bb cc");
    w.apply(Edit::SetRuns {
        id,
        runs: vec![
            Run::default(),
            Run {
                len: 3,
                ..Run::default()
            },
        ],
    })
    .unwrap();
    w.apply(Edit::SetRuns {
        id,
        runs: vec![
            Run {
                len: 3,
                ..Run::default()
            },
            bold(2),
        ],
    })
    .unwrap();
    // "bb" is bold; replace "cc" at the end and the bold part stays on "bb"
    w.apply(Edit::SetText {
        id,
        text: "aa bb dddd".into(),
    })
    .unwrap();
    assert_eq!(
        runs(&w, id),
        [
            Run {
                len: 3,
                ..Run::default()
            },
            bold(2)
        ]
    );
}

#[test]
fn styling_is_saved_and_a_plain_text_region_adds_nothing() {
    let (mut w, id) = sheet("hello world");
    let plain = serde_json::to_string(w.region(id).unwrap()).unwrap();
    assert!(!plain.contains("runs"), "{plain}");
    w.apply(Edit::SetRuns {
        id,
        runs: vec![bold(5)],
    })
    .unwrap();
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(runs(&back, id), [bold(5)]);
}

#[test]
fn styling_on_a_region_that_is_not_text_is_refused() {
    let mut w = Worksheet::new("t");
    let r = w.new_region(RegionKind::math("a := 1"), Point::default());
    let id = r.id;
    w.apply(Edit::InsertRegions {
        regions: vec![(0, r)],
    })
    .unwrap();
    assert!(w
        .apply(Edit::SetRuns {
            id,
            runs: vec![bold(1)]
        })
        .is_err());
}

#[test]
fn a_size_is_kept_within_range_saved_and_undone() {
    let (mut w, id) = sheet("Title");
    let sized = |pt: u8| Run {
        len: 5,
        style: RunStyle {
            size: Some(pt),
            colour: Some(opencalc_core::document::Colour::rgb(255, 255, 255)),
            ..RunStyle::default()
        },
    };
    let mut h = History::default();
    h.apply(
        &mut w,
        Edit::SetRuns {
            id,
            runs: vec![sized(200)],
        },
    )
    .unwrap();
    assert_eq!(runs(&w, id), [sized(96)], "too big is brought into range");
    h.seal();
    h.apply(
        &mut w,
        Edit::SetRuns {
            id,
            runs: vec![sized(1)],
        },
    )
    .unwrap();
    assert_eq!(runs(&w, id), [sized(6)]);
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(runs(&back, id), [sized(6)]);
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(runs(&w, id), [sized(96)]);
}

#[test]
fn a_fill_is_an_undoable_display_edit_only_for_text_and_is_saved() {
    use opencalc_core::document::Colour;
    let (mut w, id) = sheet("Heading");
    let e = w.eval_revision();
    let red = Some(Colour::Rgba([237, 28, 36, 255]));
    let mut h = History::default();
    h.apply(&mut w, Edit::SetFill { id, fill: red }).unwrap();
    assert_eq!(w.eval_revision(), e, "a fill changes no result");
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.region(id).unwrap().fill, red);
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(w.region(id).unwrap().fill, None);
    // only text has one
    let m = w.new_region(RegionKind::math("a := 1"), Point::default());
    let math = m.id;
    w.apply(Edit::InsertRegions {
        regions: vec![(1, m)],
    })
    .unwrap();
    assert!(w
        .apply(Edit::SetFill {
            id: math,
            fill: red
        })
        .is_err());
    // a locked region refuses
    w.apply(Edit::SetLocked { id, locked: true }).unwrap();
    assert!(w.apply(Edit::SetFill { id, fill: red }).is_err());
}

#[test]
fn alignment_is_undoable_saved_and_left_alone_when_left() {
    use opencalc_core::document::{FontStyle, TextAlign};
    let (mut w, id) = sheet("Page 1");
    let mut h = History::default();
    let style = FontStyle {
        align: TextAlign::Centre,
        ..FontStyle::default()
    };
    h.apply(&mut w, Edit::SetFontStyle { id, style }).unwrap();
    assert_eq!(w.region(id).unwrap().style.align, TextAlign::Centre);
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.region(id).unwrap().style.align, TextAlign::Centre);
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(w.region(id).unwrap().style.align, TextAlign::Left);
    // a left aligned block adds nothing to the file
    let json = String::from_utf8_lossy(&save_bytes(&w).unwrap()).into_owned();
    assert!(!json.contains("align"));
}

#[test]
fn wrap_and_overflow_are_saved_only_when_they_differ_and_undo() {
    use opencalc_core::document::{FontStyle, TextOverflow};
    let (mut w, id) = sheet("Long text");
    let json = String::from_utf8_lossy(&save_bytes(&w).unwrap()).into_owned();
    assert!(
        !json.contains("wrap") && !json.contains("overflow"),
        "plain adds nothing"
    );
    let mut h = History::default();
    let style = FontStyle {
        wrap: false,
        overflow: TextOverflow::Ellipsis,
        ..FontStyle::default()
    };
    h.apply(&mut w, Edit::SetFontStyle { id, style }).unwrap();
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.region(id).unwrap().style, style);
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(w.region(id).unwrap().style, FontStyle::default());
}

#[test]
fn shrink_to_fit_is_saved_and_read_back() {
    use opencalc_core::document::{FontStyle, TextOverflow};
    let (mut w, id) = sheet("A long heading");
    let style = FontStyle {
        wrap: false,
        overflow: TextOverflow::Shrink,
        ..FontStyle::default()
    };
    w.apply(Edit::SetFontStyle { id, style }).unwrap();
    let json = String::from_utf8_lossy(&save_bytes(&w).unwrap()).into_owned();
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.region(id).unwrap().style, style);
    let _ = json;
}

#[test]
fn a_text_colour_may_be_any_colour_and_a_bad_one_is_dropped() {
    use opencalc_core::document::Colour;
    let (mut w, id) = sheet("Title");
    let mut h = History::default();
    let run = |colour| Run {
        len: 5,
        style: RunStyle {
            colour: Some(colour),
            ..RunStyle::default()
        },
    };
    let exact = Colour::Rgba([12, 200, 99, 255]);
    h.apply(
        &mut w,
        Edit::SetRuns {
            id,
            runs: vec![run(exact)],
        },
    )
    .unwrap();
    assert_eq!(w.region(id).unwrap().runs, vec![run(exact)]);
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.region(id).unwrap().runs, vec![run(exact)]);
    // a palette colour with a shade is kept; one that is not there, and "automatic", are not
    let themed = Colour::theme(4, 2);
    h.apply(
        &mut w,
        Edit::SetRuns {
            id,
            runs: vec![run(themed)],
        },
    )
    .unwrap();
    assert_eq!(w.region(id).unwrap().runs, vec![run(themed)]);
    for bad in [Colour::theme(99, 0), Colour::Auto] {
        h.apply(
            &mut w,
            Edit::SetRuns {
                id,
                runs: vec![run(bad)],
            },
        )
        .unwrap();
        assert!(w.region(id).unwrap().runs.is_empty(), "{bad:?}");
    }
}

#[test]
fn a_set_height_and_where_the_text_sits_are_saved_and_undone() {
    use opencalc_core::document::{FontStyle, Size, VerticalAlign, AUTO_HEIGHT};
    let (mut w, id) = sheet("Heading");
    assert_eq!(
        w.region(id).unwrap().set_height(),
        None,
        "a new block follows its text"
    );
    let mut h = History::default();
    let width = w.region(id).unwrap().size.w;
    h.apply(
        &mut w,
        Edit::SetRegionSize {
            id,
            size: Size::new(width, 60.0),
        },
    )
    .unwrap();
    let style = FontStyle {
        valign: VerticalAlign::Middle,
        ..FontStyle::default()
    };
    h.apply(&mut w, Edit::SetFontStyle { id, style }).unwrap();
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    let r = back.region(id).unwrap();
    assert_eq!(
        (r.set_height(), r.style.valign),
        (Some(60.0), VerticalAlign::Middle)
    );
    assert!(h.undo(&mut w).unwrap() && h.undo(&mut w).unwrap());
    let r = w.region(id).unwrap();
    assert_eq!(
        (r.size.h, r.style.valign),
        (AUTO_HEIGHT, VerticalAlign::Top)
    );
    // only text has one
    let m = w.new_region(RegionKind::math("a := 1"), Point::default());
    assert_eq!(m.set_height(), None);
}

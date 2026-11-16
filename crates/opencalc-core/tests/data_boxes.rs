//! Data boxes: blocks that show and edit one piece of document data. A kind of their own,
//! so a box that writes to the data is never mistaken for text.

use opencalc_core::check::check;
use opencalc_core::document::{DataBoxSpec, Point, Region, RegionKind, Worksheet};
use opencalc_core::edit::{Edit, EditError, History};
use opencalc_core::persist::{load_bytes, save_bytes};

fn with_box(name: &str) -> (Worksheet, opencalc_core::document::RegionId) {
    let mut w = Worksheet::new("t");
    let r = w.new_region(RegionKind::data_box(name), Point::new(10.0, 10.0));
    let id = r.id;
    w.apply(Edit::InsertRegions {
        regions: vec![(0, r)],
    })
    .unwrap();
    (w, id)
}

fn spec(w: &Worksheet, id: opencalc_core::document::RegionId) -> DataBoxSpec {
    match &w.region(id).unwrap().kind {
        RegionKind::DataBox(s) => (**s).clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_data_box_is_its_own_kind_with_a_label_and_is_saved() {
    let (w, id) = with_box("doc_no");
    assert_eq!(w.region(id).unwrap().kind.label(), "Data box");
    assert_eq!(spec(&w, id).label, "Doc no");
    assert!(w.region(id).unwrap().kind.is_editable());
    assert!(w.region(id).unwrap().kind.is_auto_sized());
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back, w);
}

#[test]
fn its_settings_are_edited_repaired_and_undone_and_only_a_data_box_has_them() {
    let (mut w, id) = with_box("rev");
    let mut h = History::default();
    let next = DataBoxSpec {
        name: "page".into(),
        label: "Revision".into(),
        label_width: 80.0,
    };
    h.apply(
        &mut w,
        Edit::SetDataBox {
            id,
            spec: Box::new(next),
        },
    )
    .unwrap();
    let now = spec(&w, id);
    assert_eq!(now.name, "", "a name that is taken is disconnected");
    assert_eq!((now.label.as_str(), now.label_width), ("Revision", 80.0));
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(spec(&w, id).name, "rev");
    // a text block is refused
    let t = w.new_region(RegionKind::Text { text: "x".into() }, Point::default());
    let text = t.id;
    w.apply(Edit::InsertRegions {
        regions: vec![(1, t)],
    })
    .unwrap();
    assert_eq!(
        w.apply(Edit::SetDataBox {
            id: text,
            spec: Box::default()
        }),
        Err(EditError::WrongKind(text))
    );
}

#[test]
fn a_data_box_may_be_on_a_master_and_an_unnamed_one_is_a_warning() {
    let (mut w, _) = with_box("");
    let found = check(&w);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].message.contains("not connected"));
    let (edit, m) = w.add_master_edit("M").unwrap();
    w.apply(edit).unwrap();
    let b: Region = w.new_region(RegionKind::data_box("rev"), Point::default());
    let edit = w.add_to_master_edit(m, vec![b]).unwrap();
    assert!(w.apply(edit).is_ok());
}

#[test]
fn a_data_box_may_have_a_set_height_that_is_saved_and_undone() {
    use opencalc_core::document::Size;
    let (mut w, id) = with_box("rev");
    assert_eq!(w.region(id).unwrap().set_height(), None);
    let width = w.region(id).unwrap().size.w;
    let mut h = History::default();
    h.apply(
        &mut w,
        Edit::SetRegionSize {
            id,
            size: Size::new(width, 48.0),
        },
    )
    .unwrap();
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.region(id).unwrap().set_height(), Some(48.0));
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(w.region(id).unwrap().set_height(), None);
}

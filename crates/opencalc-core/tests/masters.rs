//! Page masters: named pages of blocks that pages use. Everything undoes, the choices
//! move with their pages, and a master holds no calculation.

use opencalc_core::document::{Colour, MasterId, Point, Region, RegionKind, Worksheet};
use opencalc_core::edit::{Edit, History};
use opencalc_core::persist::{load_bytes, save_bytes};

fn text(w: &mut Worksheet, s: &str) -> Region {
    w.new_region(RegionKind::Text { text: s.into() }, Point::new(10.0, 10.0))
}

/// A worksheet with three pages, and masters "A" and "B", B holding one text block.
fn sheet() -> (Worksheet, History, MasterId, MasterId) {
    let mut w = Worksheet::new("t");
    let mut h = History::default();
    w.apply(Edit::SetPages(3)).unwrap();
    let (edit, a) = w.add_master_edit("A").unwrap();
    h.apply(&mut w, edit).unwrap();
    let (edit, b) = w.add_master_edit("B").unwrap();
    h.apply(&mut w, edit).unwrap();
    let block = text(&mut w, "Footer {page}");
    let edit = w.add_to_master_edit(b, vec![block]).unwrap();
    h.apply(&mut w, edit).unwrap();
    (w, h, a, b)
}

fn assign(w: &mut Worksheet, h: &mut History, page: usize, m: Option<MasterId>) {
    let edit = w.assign_master_edit(page, m).unwrap();
    h.apply(w, edit).unwrap();
}

#[test]
fn a_master_is_added_named_filled_and_every_step_undoes() {
    let (mut w, mut h, a, b) = sheet();
    assert_eq!(w.masters().len(), 2);
    assert_eq!(w.master(b).unwrap().regions.len(), 1);
    let edit = w.rename_master_edit(a, "  Title\npage ").unwrap();
    h.apply(&mut w, edit).unwrap();
    assert_eq!(w.master(a).unwrap().name, "Title page");
    for _ in 0..4 {
        assert!(h.undo(&mut w).unwrap());
    }
    assert!(w.masters().is_empty());
    assert!(h.redo(&mut w).unwrap());
    assert_eq!(w.masters().len(), 1);
}

#[test]
fn a_page_uses_a_master_and_removing_the_master_frees_the_page_and_undo_restores_it() {
    let (mut w, mut h, a, b) = sheet();
    assign(&mut w, &mut h, 0, Some(a));
    assign(&mut w, &mut h, 2, Some(b));
    assert_eq!(w.master_of_page(2).unwrap().id, b);
    assert!(w.master_of_page(1).is_none());
    let edit = w.remove_master_edit(b).unwrap();
    h.apply(&mut w, edit).unwrap();
    assert!(w.master_of_page(2).is_none());
    assert_eq!(
        w.page_masters(),
        [Some(a)],
        "trailing pages with none are dropped"
    );
    assert!(h.undo(&mut w).unwrap());
    assert_eq!(w.master_of_page(2).unwrap().id, b);
    assert_eq!(
        w.master(b).unwrap().regions.len(),
        1,
        "its blocks come back"
    );
}

#[test]
fn a_block_on_a_master_is_edited_like_any_other_by_its_number() {
    let (mut w, mut h, _, b) = sheet();
    let id = w.master(b).unwrap().regions[0].id;
    assert_eq!(w.master_of_region(id), Some(b));
    let red = Some(Colour::Rgba([237, 28, 36, 255]));
    h.apply(
        &mut w,
        Edit::SetText {
            id,
            text: "Rev {rev}".into(),
        },
    )
    .unwrap();
    h.seal();
    h.apply(&mut w, Edit::SetFill { id, fill: red }).unwrap();
    h.seal();
    h.apply(
        &mut w,
        Edit::MoveRegions {
            moves: vec![(id, Point::new(40.0, 50.0))],
        },
    )
    .unwrap();
    let r = w.region(id).unwrap();
    assert_eq!((r.fill, r.pos), (red, Point::new(40.0, 50.0)));
    assert!(w.regions().is_empty(), "it is not a block of the pages");
    for _ in 0..3 {
        assert!(h.undo(&mut w).unwrap());
    }
    let r = w.region(id).unwrap();
    assert_eq!((r.fill, r.pos), (None, Point::new(10.0, 10.0)));
}

#[test]
fn a_master_holds_no_calculation_and_no_block_number_is_used_twice() {
    let (mut w, _, a, b) = sheet();
    let math = w.new_region(RegionKind::math("a := 1"), Point::default());
    let math_id = math.id;
    assert_eq!(
        w.apply(w.add_to_master_edit(a, vec![math]).unwrap()),
        Err(opencalc_core::edit::EditError::NotForAMaster(math_id))
    );
    // a number already on a page, or on another master, is refused
    let on_page = text(&mut w, "x");
    let id = on_page.id;
    w.apply(Edit::InsertRegions {
        regions: vec![(0, on_page.clone())],
    })
    .unwrap();
    assert!(w
        .apply(w.add_to_master_edit(a, vec![on_page]).unwrap())
        .is_err());
    let copy = w.master(b).unwrap().regions[0].clone();
    assert!(w
        .apply(w.add_to_master_edit(a, vec![copy]).unwrap())
        .is_err());
    assert!(w.region(id).is_some());
    assert!(
        w.master(a).unwrap().regions.is_empty(),
        "a refused edit changes nothing"
    );
    assert!(w.add_master_edit("x").is_ok());
    assert_eq!(w.math_regions().len(), 0);
}

#[test]
fn a_page_cannot_use_a_master_that_does_not_exist() {
    let (w, _, _, _) = sheet();
    assert!(w.assign_master_edit(0, Some(MasterId(99))).is_err());
}

#[test]
fn the_choices_move_with_their_pages() {
    let (mut w, mut h, a, b) = sheet();
    // pages: 0 -> A, 1 -> none, 2 -> B
    assign(&mut w, &mut h, 0, Some(a));
    assign(&mut w, &mut h, 2, Some(b));
    // a page added after page 0 uses A, and pushes B to page 3
    let edit = w.insert_page_edit(1, 3).unwrap();
    h.apply(&mut w, edit).unwrap();
    assert_eq!(w.page_masters(), [Some(a), Some(a), None, Some(b)]);
    // moving page 3 to the front takes its master along
    let edit = w.move_page_edit(3, 0, 4).unwrap();
    h.apply(&mut w, edit).unwrap();
    assert_eq!(w.page_masters(), [Some(b), Some(a), Some(a)]);
    // removing the first page drops its choice and shifts the rest up
    let edit = w.remove_page_edit(0, 4).unwrap();
    h.apply(&mut w, edit).unwrap();
    assert_eq!(w.page_masters(), [Some(a), Some(a)]);
    // and each of these is one undo step
    for _ in 0..3 {
        assert!(h.undo(&mut w).unwrap());
    }
    assert_eq!(w.page_masters(), [Some(a), None, Some(b)]);
}

#[test]
fn masters_and_choices_are_saved() {
    let (mut w, mut h, a, b) = sheet();
    assign(&mut w, &mut h, 1, Some(b));
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back, w);
    assert_eq!(back.master_of_page(1).unwrap().id, b);
    assert!(back.master_of_page(0).is_none());
    let id = back.master(b).unwrap().regions[0].id;
    // a later block does not reuse a number a master block has
    let mut back = back;
    assert!(
        back.new_region(
            RegionKind::Text {
                text: String::new()
            },
            Point::default()
        )
        .id
        .0 > id.0
    );
    let _ = a;
}

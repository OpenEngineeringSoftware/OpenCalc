//! Adding, moving and removing pages: where the blocks end up, and that each is one
//! undo step.

use opencalc_core::document::{page_of, Point, RegionId, RegionKind, Worksheet, PAGE_GAP};
use opencalc_core::edit::{Edit, EditError, History};
use opencalc_core::persist::{load_bytes, save_bytes};

fn stride(w: &Worksheet) -> f32 {
    w.page().size().1 + PAGE_GAP
}

/// A worksheet with one block 50 units down each of `n` pages. Block `k` is on page `k`.
fn sheet(n: usize) -> (Worksheet, Vec<RegionId>) {
    let mut w = Worksheet::new("t");
    let mut ids = Vec::new();
    for k in 0..n {
        let y = k as f32 * stride(&w) + 50.0;
        let r = w.new_region(RegionKind::math("a := 1"), Point::new(100.0, y));
        ids.push(r.id);
        let at = w.regions().len();
        w.apply(Edit::InsertRegions {
            regions: vec![(at, r)],
        })
        .unwrap();
    }
    w.apply(Edit::SetPages(n)).unwrap();
    (w, ids)
}

fn page_of_block(w: &Worksheet, id: RegionId, total: usize) -> usize {
    page_of(&w.page(), w.region(id).unwrap().pos.y, total)
}

fn pages_of(w: &Worksheet, ids: &[RegionId], total: usize) -> Vec<usize> {
    ids.iter().map(|id| page_of_block(w, *id, total)).collect()
}

#[test]
fn a_new_page_goes_where_asked_and_pushes_the_rest_down() {
    let (mut w, ids) = sheet(3);
    let edit = w.insert_page_edit(1, 3).unwrap();
    w.apply(edit).unwrap();
    assert_eq!(w.pages(), 4);
    assert_eq!(
        pages_of(&w, &ids, 4),
        [0, 2, 3],
        "page 2 is the new blank one"
    );
    // Where a block sat on its page does not change.
    let y = w.region(ids[1]).unwrap().pos.y;
    assert!((y - (2.0 * stride(&w) + 50.0)).abs() < 0.01);
}

#[test]
fn a_page_can_be_added_at_the_end() {
    let (mut w, ids) = sheet(2);
    let edit = w.insert_page_edit(2, 2).unwrap();
    w.apply(edit).unwrap();
    assert_eq!(w.pages(), 3);
    assert_eq!(pages_of(&w, &ids, 3), [0, 1]);
    assert_eq!(w.insert_page_edit(5, 2), Err(EditError::NoSuchPage(5)));
}

#[test]
fn removing_a_page_takes_its_blocks_and_pulls_the_rest_up() {
    let (mut w, ids) = sheet(3);
    let edit = w.remove_page_edit(1, 3).unwrap();
    w.apply(edit).unwrap();
    assert_eq!(w.pages(), 2);
    assert!(w.region(ids[1]).is_none());
    assert_eq!(page_of_block(&w, ids[0], 2), 0);
    assert_eq!(page_of_block(&w, ids[2], 2), 1);
}

#[test]
fn the_only_page_stays_and_a_locked_block_stops_a_removal() {
    let (w, _) = sheet(1);
    assert_eq!(w.remove_page_edit(0, 1), Err(EditError::LastPage));
    let (mut w, ids) = sheet(2);
    w.apply(Edit::SetLocked {
        id: ids[1],
        locked: true,
    })
    .unwrap();
    assert_eq!(w.remove_page_edit(1, 2), Err(EditError::Locked(ids[1])));
    // A locked block on a later page still moves up with it.
    let edit = w.remove_page_edit(0, 2).unwrap();
    w.apply(edit).unwrap();
    assert_eq!(page_of_block(&w, ids[1], 1), 0);
}

#[test]
fn moving_a_page_takes_its_blocks_with_it() {
    let (mut w, ids) = sheet(4);
    let edit = w.move_page_edit(0, 2, 4).unwrap();
    w.apply(edit).unwrap();
    assert_eq!(pages_of(&w, &ids, 4), [2, 0, 1, 3]);
    let edit = w.move_page_edit(3, 1, 4).unwrap();
    w.apply(edit).unwrap();
    assert_eq!(pages_of(&w, &ids, 4), [3, 0, 2, 1]);
    assert_eq!(w.move_page_edit(0, 4, 4), Err(EditError::NoSuchPage(4)));
}

#[test]
fn moving_a_page_onto_itself_changes_nothing() {
    let (mut w, _) = sheet(3);
    let rev = w.revision();
    let edit = w.move_page_edit(1, 1, 3).unwrap();
    assert!(!w.apply(edit).unwrap().changed);
    assert_eq!(w.revision(), rev);
}

#[test]
fn each_is_one_undo_step() {
    let (mut w, _) = sheet(3);
    let before = w.clone();
    let mut h = History::default();
    let edit = w.insert_page_edit(0, 3).unwrap();
    h.apply(&mut w, edit).unwrap();
    h.seal();
    let edit = w.move_page_edit(0, 1, 4).unwrap();
    h.apply(&mut w, edit).unwrap();
    h.seal();
    let edit = w.remove_page_edit(2, 4).unwrap();
    h.apply(&mut w, edit).unwrap();
    assert_eq!(w.pages(), 3);
    let mut steps = 0;
    while h.undo(&mut w).unwrap() {
        steps += 1;
    }
    assert_eq!(steps, 3);
    assert_eq!(w, before);
}

#[test]
fn blank_pages_are_saved_and_one_page_adds_nothing_to_the_file() {
    let mut w = Worksheet::new("t");
    let plain = save_bytes(&w).unwrap();
    w.apply(Edit::SetPages(5)).unwrap();
    let back = load_bytes(&save_bytes(&w).unwrap()).unwrap().worksheet;
    assert_eq!(back.pages(), 5);
    w.apply(Edit::SetPages(1)).unwrap();
    assert_eq!(save_bytes(&w).unwrap(), plain);
    w.apply(Edit::SetPages(0)).unwrap();
    assert_eq!(w.pages(), 1, "never fewer than one");
}

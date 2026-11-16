//! Editing a page master in the running app: the canvas shows only the master, block
//! commands act on it, the document is left alone, and Done goes back.

#![cfg(test)]

use opencalc_core::document::{MasterId, RegionKind};
use opencalc_core::edit::Edit;

use super::Harness;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;

/// What the Pages tab's Edit button does.
fn open(h: &mut Harness, id: MasterId) {
    crate::app::dispatch::apply_canvas(&mut h.app.state, 0, vec![CanvasCmd::OpenMaster(id)]);
    h.settle();
}

/// The sample worksheet with an empty master "Standard" open for editing.
fn editing() -> (Harness, MasterId) {
    let mut h = Harness::new();
    h.settle();
    let sheet = &mut h.app.state.sheets[0];
    let (edit, id) = sheet.doc.add_master_edit("Standard").unwrap();
    sheet.edit(edit);
    sheet.seal();
    open(&mut h, id);
    h.settle();
    (h, id)
}

/// Text typed into the master's last block, so it is not an empty block the app drops.
fn type_into_the_new_block(h: &mut Harness, id: MasterId) -> opencalc_core::document::RegionId {
    let block = h.sheet().doc.master(id).unwrap().regions.last().unwrap().id;
    h.app.state.sheets[0].edit(Edit::SetText {
        id: block,
        text: "Rev P01".into(),
    });
    h.settle();
    block
}

#[test]
fn opening_a_master_shows_it_alone_and_done_goes_back_to_where_the_document_was() {
    let mut h = Harness::new();
    h.settle();
    let sheet = &mut h.app.state.sheets[0];
    let (edit, id) = sheet.doc.add_master_edit("Standard").unwrap();
    sheet.edit(edit);
    sheet.view.offset.y = -300.0;
    sheet.canvas.selection = vec![sheet.doc.regions()[0].id];
    let before = sheet.view.clone();
    open(&mut h, id);
    h.settle();
    assert_eq!(h.sheet().master_view, Some(id));
    assert!(h.sheet().canvas.selection.is_empty());
    assert!(
        h.sheet().shown_regions().is_empty(),
        "none of the document's blocks"
    );
    assert!(h.app.registry().allows(CommandId::MasterDone));
    h.command(CommandId::MasterDone);
    h.settle();
    assert_eq!(h.sheet().master_view, None);
    assert_eq!(
        h.sheet().view.offset,
        before.offset,
        "the document is where it was"
    );
    assert!(!h.app.registry().allows(CommandId::MasterDone));
}

#[test]
fn a_block_added_while_editing_goes_on_the_master_and_not_the_document() {
    let (mut h, id) = editing();
    let pages_before = h.sheet().doc.regions().len();
    h.command(CommandId::InsertText);
    h.settle();
    assert_eq!(
        h.sheet().doc.regions().len(),
        pages_before,
        "the document is untouched"
    );
    let on_master = h.sheet().doc.master(id).unwrap().regions.len();
    assert_eq!(on_master, 1);
    type_into_the_new_block(&mut h, id);
    // a rectangle drawn with the pen
    crate::app::dispatch::apply_canvas(
        &mut h.app.state,
        0,
        vec![CanvasCmd::DrawShape {
            kind: opencalc_core::document::ShapeKind::Rectangle,
            pos: opencalc_core::document::Point::new(40.0, 20.0),
            size: opencalc_core::document::Size::new(300.0, 60.0),
            flip: (false, false),
        }],
    );
    h.settle();
    assert_eq!(h.sheet().doc.master(id).unwrap().regions.len(), 2);
    // each is one undo step
    h.command(CommandId::EditUndo);
    assert_eq!(h.sheet().doc.master(id).unwrap().regions.len(), 1);
    // then the typing, then the text block itself
    h.command(CommandId::EditUndo);
    h.command(CommandId::EditUndo);
    assert!(h.sheet().doc.master(id).unwrap().regions.is_empty());
}

#[test]
fn a_master_cannot_be_given_a_calculation_and_the_buttons_say_why() {
    let (mut h, _) = editing();
    let registry = h.app.registry();
    for command in [
        CommandId::InsertMath,
        CommandId::InsertPlot,
        CommandId::InsertTable,
        CommandId::DocPageAdd,
    ] {
        assert!(!registry.allows(command), "{command:?}");
        assert!(
            registry.why_not(command).unwrap().contains("master"),
            "{command:?}"
        );
    }
    assert!(registry.allows(CommandId::InsertText));
    assert!(registry.allows(CommandId::InsertPicture));
    // typing on the blank page makes text, not a calculation
    crate::app::dispatch::apply_canvas(
        &mut h.app.state,
        0,
        vec![CanvasCmd::TypeAhead("Rev P01".into())],
    );
    let m = h.sheet().master_view.unwrap();
    let blocks = &h.sheet().doc.master(m).unwrap().regions;
    assert!(matches!(&blocks[0].kind, RegionKind::Text { text } if text == "Rev P01"));
}

#[test]
fn deleting_duplicating_and_moving_work_on_the_master_and_edits_find_its_blocks() {
    let (mut h, id) = editing();
    h.command(CommandId::InsertText);
    h.settle();
    let block = type_into_the_new_block(&mut h, id);
    h.command(CommandId::EditDuplicate);
    h.settle();
    assert_eq!(h.sheet().doc.master(id).unwrap().regions.len(), 2);
    h.command(CommandId::EditSelectAll);
    assert_eq!(
        h.sheet().canvas.selection.len(),
        2,
        "select all is the master's blocks"
    );
    h.command(CommandId::RegionDelete);
    h.settle();
    assert!(h.sheet().doc.master(id).unwrap().regions.is_empty());
    h.command(CommandId::EditUndo);
    assert_eq!(h.sheet().doc.master(id).unwrap().regions.len(), 2);
    assert!(h.sheet().doc.region(block).is_some());
}

#[test]
fn a_master_added_from_the_pages_tab_opens_for_editing_after_it_exists() {
    let mut h = Harness::new();
    h.settle();
    let (edit, id) = h.sheet().doc.add_master_edit("Master 1").unwrap();
    crate::app::dispatch::apply_canvas(
        &mut h.app.state,
        0,
        vec![
            CanvasCmd::Edit(edit),
            CanvasCmd::Seal,
            CanvasCmd::OpenMaster(id),
        ],
    );
    assert_eq!(h.sheet().master_view, Some(id));
}

#[test]
fn a_new_worksheet_starts_with_the_standard_master_on_every_page_and_is_not_modified() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::FileNew);
    h.settle();
    let sheet = h.sheet();
    assert_eq!(sheet.doc.masters().len(), 1);
    assert_eq!(sheet.doc.master_of_page(0).unwrap().name, "Standard");
    assert_eq!(sheet.doc.master_of_page(9).unwrap().name, "Standard");
    assert!(sheet.doc.regions().is_empty(), "nothing on the page");
    assert!(!sheet.dirty(), "a new worksheet has nothing to save");
    assert!(!sheet.can_undo(), "and nothing to undo");
}

#[test]
fn typing_in_a_data_box_changes_the_data_and_the_box_stays_linked() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::FileNewNote);
    h.settle();
    let note = h.app.state.active.unwrap();
    // the Revision box of the Project Details form is a text block that is only {rev}
    let rev_box = h
        .sheet()
        .doc
        .regions()
        .iter()
        .find(|r| matches!(&r.kind, RegionKind::Text { text } if text == "{rev}"))
        .map(|r| r.id)
        .expect("the revision box");
    h.app.state.sheets[note].canvas.selection = vec![rev_box];
    h.app.state.sheets[note].canvas.editing = Some(rev_box);
    h.app.state.sheets[note].canvas.focus_edit = true;
    h.settle();
    h.type_text("P07");
    let doc = &h.sheet().doc;
    assert_eq!(doc.property("rev"), Some("P07"), "the data changed");
    assert!(
        matches!(&doc.region(rev_box).unwrap().kind, RegionKind::Text { text } if text == "{rev}"),
        "the box is still the field"
    );
}

#[test]
fn copy_and_paste_work_on_a_master_and_keep_the_look_and_leave_out_calculations() {
    let (mut h, id) = editing();
    h.command(CommandId::InsertText);
    h.settle();
    let block = type_into_the_new_block(&mut h, id);
    h.app.state.sheets[0].edit(Edit::SetFill {
        id: block,
        fill: Some(opencalc_core::document::Colour::Rgba([237, 28, 36, 255])),
    });
    h.app.state.sheets[0].canvas.selection = vec![block];
    h.command(CommandId::ClipboardCopy);
    h.command(CommandId::ClipboardPaste);
    h.settle();
    let blocks = &h.sheet().doc.master(id).unwrap().regions;
    assert_eq!(blocks.len(), 2, "the copy is on the master");
    assert!(blocks[1].fill.is_some(), "and keeps its fill");
    // the paste is one undo step
    h.command(CommandId::EditUndo);
    assert_eq!(h.sheet().doc.master(id).unwrap().regions.len(), 1);
}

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
fn typing_in_a_data_box_changes_the_data_and_text_is_never_unlinked() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::FileNewNote);
    h.settle();
    let note = h.app.state.active.unwrap();
    // the Revision box of the Project Details form is a data box connected to rev
    let rev_box = h
        .sheet()
        .doc
        .regions()
        .iter()
        .find(|r| matches!(&r.kind, RegionKind::DataBox(d) if d.name == "rev"))
        .map(|r| r.id)
        .expect("the revision box");
    h.app.state.sheets[note].canvas.selection = vec![rev_box];
    h.app.state.sheets[note].canvas.editing = Some(rev_box);
    h.app.state.sheets[note].canvas.focus_edit = true;
    h.settle();
    h.type_text("P07");
    assert_eq!(
        h.sheet().doc.property("rev"),
        Some("P07"),
        "the data changed"
    );
    assert!(
        h.sheet().doc.region(rev_box).is_some(),
        "the box is still there"
    );
}

#[test]
fn a_text_block_with_a_field_in_it_edits_its_own_text_not_the_data() {
    let mut h = Harness::new();
    h.settle();
    h.command(CommandId::FileNewNote);
    h.settle();
    let note = h.app.state.active.unwrap();
    let mut data = h.sheet().doc.properties().to_vec();
    data.iter_mut().find(|p| p.name == "rev").unwrap().value = "P01".into();
    h.app.state.sheets[note].edit(Edit::SetProperties(data));
    h.command(CommandId::InsertText);
    h.settle();
    let id = *h.sheet().canvas.selection.first().unwrap();
    h.type_text("{rev}");
    assert!(
        matches!(&h.sheet().doc.region(id).unwrap().kind, RegionKind::Text { text } if text == "{rev}")
    );
    h.type_text("x");
    assert_eq!(
        h.sheet().doc.property("rev"),
        Some("P01"),
        "text does not write to the data"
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

#[test]
fn a_find_match_on_a_master_opens_that_master_and_one_on_a_page_goes_back() {
    use crate::app::finding::FindCmd;
    let (mut h, id) = editing();
    h.command(CommandId::InsertText);
    h.settle();
    let block = type_into_the_new_block(&mut h, id);
    // back to the document, which has its own text with the same word
    h.command(CommandId::MasterDone);
    h.settle();
    let page_block = h.app.state.sheets[0].add(
        RegionKind::Text {
            text: "Rev P01 on the page".into(),
        },
        opencalc_core::document::Point::new(100.0, 300.0),
    );
    h.app.state.apply_find(FindCmd::Query("Rev".into()));
    assert_eq!(
        h.app.state.find.matches.len(),
        1,
        "a page match only, to begin with"
    );
    h.app.state.apply_find(FindCmd::IncludeMasters(true));
    assert_eq!(h.app.state.find.matches.len(), 2);
    // the first match is on the page, the second on the master
    assert_eq!(h.app.state.find.matches[0].region, page_block);
    h.app.state.find.current = 1;
    h.app.state.go_to_match();
    assert_eq!(h.sheet().master_view, Some(id), "the master is open");
    assert_eq!(h.sheet().canvas.selection, vec![block]);
    h.app.state.find.current = 0;
    h.app.state.go_to_match();
    assert_eq!(h.sheet().master_view, None, "back on the document");
    assert_eq!(h.sheet().canvas.selection, vec![page_block]);
}

mod from_a_page {
    use super::*;
    use eframe::egui::{Event, Pos2};
    use opencalc_core::document::Point;

    /// A new worksheet whose pages use a master with one text block at (60, 40), on show.
    fn with_master() -> (Harness, MasterId, opencalc_core::document::RegionId) {
        let mut h = Harness::new();
        h.settle();
        h.command(CommandId::FileNew);
        let last = h.app.state.sheets.len() - 1;
        h.app.state.active = Some(last);
        let sheet = &mut h.app.state.sheets[last];
        let (edit, id) = sheet.doc.add_master_edit("Standard").unwrap();
        sheet.edit(edit);
        let mut block = sheet.doc.new_region(
            RegionKind::Text {
                text: "Rev P01".into(),
            },
            Point::new(60.0, 40.0),
        );
        block.size.w = 300.0;
        let block_id = block.id;
        let edit = sheet.doc.add_to_master_edit(id, vec![block]).unwrap();
        sheet.edit(edit);
        let edit = sheet.doc.assign_master_to_all_edit(Some(id)).unwrap();
        sheet.edit(edit);
        sheet.seal();
        h.settle();
        (h, id, block_id)
    }

    fn screen_of_block(h: &Harness) -> Pos2 {
        let sheet = &h.app.state.sheets[h.app.state.sheets.len() - 1];
        sheet
            .view
            .doc_to_screen(Pos2::new(100.0, 52.0), h.app.state.viewport.min)
    }

    fn double_click(h: &mut Harness, at: Pos2) {
        h.frame_with(vec![Event::PointerMoved(at)]);
        for _ in 0..2 {
            h.frame_with(vec![super::super::press(at)]);
            h.frame_with(vec![super::super::release(at)]);
        }
        h.settle();
    }

    #[test]
    fn a_double_click_on_master_content_opens_that_master_with_the_block_selected() {
        let (mut h, id, block) = with_master();
        let at = screen_of_block(&h);
        let sheet = &h.app.state.sheets[h.app.state.sheets.len() - 1];
        assert_eq!(sheet.master_view, None);
        double_click(&mut h, at);
        let sheet = &h.app.state.sheets[h.app.state.sheets.len() - 1];
        assert_eq!(sheet.master_view, Some(id));
        assert_eq!(sheet.canvas.selection, vec![block]);
    }

    #[test]
    fn a_double_click_on_an_empty_part_of_the_page_does_not() {
        let (mut h, _, _) = with_master();
        let sheet = &h.app.state.sheets[h.app.state.sheets.len() - 1];
        let at = sheet
            .view
            .doc_to_screen(Pos2::new(300.0, 500.0), h.app.state.viewport.min);
        double_click(&mut h, at);
        let sheet = &h.app.state.sheets[h.app.state.sheets.len() - 1];
        assert_eq!(sheet.master_view, None);
    }
}

//! Pictures of the ribbon-first layout (`docs/UI_STRUCTURE.md`): every ordinary tab, every
//! contextual tab with its kind of block selected, a table typed in place, the Problems pane,
//! the Document data window and a master being edited. Ignored by default. Run with
//! `OPENCALC_SHOTS=<existing folder> cargo test -p opencalc-app ribbon_pictures -- --ignored`.

#![cfg(test)]

use eframe::egui::Event;
use opencalc_core::document::{Point, RegionId, RegionKind, ShapeKind};

use super::shots::{capture, save};
use super::{Harness, F};
use crate::commands::CommandId;

fn select(h: &mut Harness, ids: &[RegionId]) {
    h.app.state.sheets[0].canvas.selection = ids.to_vec();
    h.app.state.sheets[0].canvas.editing = None;
    h.frame();
}

fn pick(h: &mut Harness, title: &str) {
    let i = h.app.ribbon.tab_titled(title).expect(title);
    h.app.ribbon.pick(&mut h.app.ribbon_state, i);
}

#[test]
#[ignore]
fn ribbon_pictures() {
    let Some(dir) = std::env::var_os("OPENCALC_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let mut h = Harness::new();
    crate::fonts::install(&h.ctx);
    h.app.state.default_layout();
    h.settle();
    save(&dir, "r00-home", &capture(&mut h));
    for (n, title) in ["Insert", "Draw", "Calculate", "Page", "View", "Help"]
        .into_iter()
        .enumerate()
    {
        pick(&mut h, title);
        save(
            &dir,
            &format!("r0{}-{}", n + 1, title.to_lowercase()),
            &capture(&mut h),
        );
    }
    pick(&mut h, "Home");

    select(&mut h, &[F]);
    save(&dir, "r10-math", &capture(&mut h));
    let plot = h
        .sheet()
        .doc
        .regions()
        .iter()
        .find(|r| matches!(r.kind, RegionKind::Plot(_)))
        .map(|r| r.id);
    if let Some(plot) = plot {
        select(&mut h, &[plot]);
        save(&dir, "r11-plot", &capture(&mut h));
    }
    let at = Point::new(440.0, 330.0);
    let note = RegionKind::Text {
        text: "A note on the page".into(),
    };
    let kinds = [
        ("r12-text", note),
        ("r13-shape", RegionKind::shape(ShapeKind::Rectangle)),
        ("r14-line", RegionKind::shape(ShapeKind::Line)),
        ("r15-table", RegionKind::table()),
        ("r16-picture", RegionKind::picture()),
        ("r17-databox", RegionKind::data_box("rev")),
    ];
    let mut table = None;
    for (name, kind) in kinds {
        let is_table = matches!(kind, RegionKind::Table(_));
        let id = h.app.state.sheets[0].add(kind, at);
        select(&mut h, &[id]);
        save(&dir, name, &capture(&mut h));
        if is_table {
            table = Some(id);
        }
        h.command(CommandId::RegionDelete);
        if is_table {
            // Keep the table for typing in place below.
            h.command(CommandId::EditUndo);
        }
    }
    if let Some(id) = table {
        select(&mut h, &[id]);
        h.command(CommandId::TableEditCells);
        h.frame();
        h.frame_with(vec![Event::Text("12.5".into())]);
        h.key(eframe::egui::Key::Tab, eframe::egui::Modifiers::NONE);
        h.frame();
        h.frame_with(vec![Event::Text("kN".into())]);
        save(&dir, "r18-table-typing", &capture(&mut h));
        h.key(eframe::egui::Key::Escape, eframe::egui::Modifiers::NONE);
    }
    select(&mut h, &[]);
    h.command(CommandId::ViewProblems);
    select(&mut h, &[F]);
    save(&dir, "r19-problems", &capture(&mut h));
    h.command(CommandId::ViewProblems);
    select(&mut h, &[]);
    h.command(CommandId::DocumentData);
    save(&dir, "r20-document-data", &capture(&mut h));
    h.command(CommandId::DocumentDataClose);
    h.command(CommandId::PageEditMaster);
    h.settle();
    save(&dir, "r21-master", &capture(&mut h));
}

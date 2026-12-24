//! The Page tab's Page setup, Background and Master groups, and the Master tab's name group.
//! Paper, orientation and margins go through their commands; the rest are edits, so all of
//! it undoes.

use eframe::egui::{self, Id, Ui};
use opencalc_core::document::{Background, MasterId, PageSetup, PaperSize, Tint, MARGIN_RANGE_MM};
use opencalc_core::edit::Edit;

use super::kit;
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::ribbon::CommandSource;
use crate::theme::Theme;

const LABEL_W: f32 = 72.0;
const NONE: &str = "None";

/// Paper size, orientation and margins.
pub fn setup(ui: &mut Ui, state: &AppState, theme: &Theme, cmds: &mut Vec<CommandId>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let page = sheet.doc.page();
    let picked = kit::labelled(ui, theme, "Size", LABEL_W, |ui| {
        kit::choose(ui, theme, "page-paper", page.paper, &PaperSize::ALL, &|p| {
            p.label().to_owned()
        })
    });
    if let Some(paper) = picked {
        cmds.push(CommandId::PagePaper(paper));
    }
    let picked = kit::labelled(ui, theme, "Orientation", LABEL_W, |ui| {
        kit::choose(
            ui,
            theme,
            "page-orientation",
            page.landscape,
            &[false, true],
            &|l| CommandId::PageLandscape(l).label().to_owned(),
        )
    });
    if let Some(landscape) = picked {
        cmds.push(CommandId::PageLandscape(landscape));
    }
    kit::labelled(ui, theme, "Margins", LABEL_W, |ui| {
        let mut mm = page.margin_mm.round();
        let (lo, hi) = MARGIN_RANGE_MM;
        let drag = egui::DragValue::new(&mut mm)
            .range(lo..=hi)
            .speed(0.25)
            .max_decimals(0);
        let width = ui.available_width() - 4.0;
        let r =
            kit::number(ui, theme, drag, "mm", width).on_hover_text("The same on all four sides");
        if r.changed() {
            cmds.push(CommandId::PageMarginMm(mm.round() as u8));
        }
    });
}

/// The background pattern, the paper colour, and whether exports keep them.
pub fn background(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let page = sheet.doc.page();
    let mut set = |next: PageSetup| {
        out.push(CanvasCmd::Edit(Edit::SetPageSetup(next)));
        out.push(CanvasCmd::Seal);
    };
    let picked = kit::labelled(ui, theme, "Pattern", LABEL_W, |ui| {
        kit::choose(
            ui,
            theme,
            "page-background",
            page.background,
            &Background::ALL,
            &|b| b.label().to_owned(),
        )
    });
    if let Some(background) = picked {
        set(PageSetup { background, ..page });
    }
    let picked = kit::labelled(ui, theme, "Paper colour", LABEL_W, |ui| {
        kit::choose(ui, theme, "page-tint", page.tint, &Tint::ALL, &|t| {
            t.label().to_owned()
        })
    });
    if let Some(tint) = picked {
        set(PageSetup { tint, ..page });
    }
    kit::row(ui, |ui| {
        let mut print = page.print_background;
        let tip = "Off: exports are on plain white, whatever the page shows here";
        if kit::check(ui, theme, &mut print, "Print the background", tip).changed() {
            set(PageSetup {
                print_background: print,
                ..page
            });
        }
    });
}

/// The master of the page in view, and making a new one or using it on every page.
pub fn master(
    ui: &mut Ui,
    state: &AppState,
    theme: &Theme,
    registry: &dyn CommandSource,
    (cmds, out): (&mut Vec<CommandId>, &mut Vec<CanvasCmd>),
) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let doc = &sheet.doc;
    let page = state.page.0.saturating_sub(1);
    let current = doc.master_of_page(page).map(|m| m.id);
    let shown = current
        .and_then(|id| doc.master(id))
        .map_or(NONE, |m| m.name.as_str());
    let mut picked: Option<Option<MasterId>> = None;
    let tip = format!(
        "The master drawn behind page {}: a banner, a title block, a page number",
        page + 1
    );
    kit::labelled(ui, theme, "Master", 48.0, |ui| {
        kit::dropdown(ui, theme, "page-master", shown, |ui| {
            if ui.selectable_label(current.is_none(), NONE).clicked() {
                picked = Some(None);
            }
            for m in doc.masters() {
                if ui
                    .selectable_label(current == Some(m.id), &m.name)
                    .clicked()
                {
                    picked = Some(Some(m.id));
                }
            }
        })
        .on_hover_text(tip);
    });
    if let Some(choice) = picked {
        if let Ok(edit) = doc.assign_master_edit(page, choice) {
            out.push(CanvasCmd::Edit(edit));
            out.push(CanvasCmd::Seal);
        }
    }
    kit::command(ui, theme, registry, CommandId::PageNewMaster, cmds);
    kit::command(ui, theme, registry, CommandId::PageMasterToAll, cmds);
}

/// The name of the master being edited, and how many pages use it.
pub fn master_name(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let Some(id) = sheet.master_view else {
        return;
    };
    let doc = &sheet.doc;
    let Some(m) = doc.master(id) else {
        return;
    };
    kit::labelled(ui, theme, "Name", 44.0, |ui| {
        // The name is kept while it is typed and changed when the field is left, so a
        // half-typed name is never an edit.
        let temp = Id::new(("master-name", id.0));
        let mut name: String = ui
            .data_mut(|d| d.get_temp(temp))
            .unwrap_or_else(|| m.name.clone());
        let r = kit::field(ui, theme, temp, &mut name, "master name", 60);
        if r.changed() {
            ui.data_mut(|d| d.insert_temp(temp, name.clone()));
        }
        if r.lost_focus() {
            if name.trim() != m.name {
                if let Ok(edit) = doc.rename_master_edit(id, &name) {
                    out.push(CanvasCmd::Edit(edit));
                    out.push(CanvasCmd::Seal);
                }
            }
            ui.data_mut(|d| d.remove::<String>(temp));
        }
    });
    let pages = (0..state.page.1.max(1))
        .filter(|k| doc.master_of_page(*k).map(|m| m.id) == Some(id))
        .count();
    let used = match pages {
        0 => "No page uses it yet".to_owned(),
        1 => "Used by 1 page".to_owned(),
        n => format!("Used by {n} pages"),
    };
    kit::note(ui, theme, &used);
}

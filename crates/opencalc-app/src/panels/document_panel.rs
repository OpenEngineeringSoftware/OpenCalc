//! The worksheet view of the Properties panel: paper, margins, background, units and
//! the header and footer. It is what the panel shows when nothing is selected, and
//! what the ribbon's Page setup button brings up. Every control pushes a command or
//! an edit; the document changes through `SetPageSetup`, `SetHeaders` and the unit
//! commands.

use eframe::egui::{self, RichText, Ui};
use opencalc_core::document::{
    Background, HeaderFooter, Notation, PageSetup, PaperSize, ResultFormat, Tint, MARGIN_RANGE_MM,
    MAX_DECIMALS,
};
use opencalc_core::edit::Edit;
use opencalc_core::registry::UnitSystem;

use super::controls::combo;
use super::header_editor::headers;
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::theme::{type_size, Theme};
use crate::widgets;

/// The command that shows results in `system`.
fn unit_command(system: UnitSystem) -> CommandId {
    match system {
        UnitSystem::Si => CommandId::UnitsSi,
        UnitSystem::Uscs => CommandId::UnitsUscs,
        UnitSystem::Cgs => CommandId::UnitsCgs,
    }
}

pub fn body(ui: &mut Ui, state: &AppState, cmds: &mut Vec<CommandId>, edits: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let page = sheet.doc.page();
    let theme = &state.theme;
    heading(ui, state, "PAGE");
    widgets::form(ui, "worksheet-grid", |ui| {
        ui.label("Paper size");
        let papers: Vec<(PaperSize, String)> = PaperSize::ALL
            .iter()
            .map(|p| (*p, p.label().to_owned()))
            .collect();
        let mut paper = page.paper;
        combo(ui, theme, "page-paper", &mut paper, &papers);
        if paper != page.paper {
            cmds.push(CommandId::PagePaper(paper));
        }
        ui.end_row();

        ui.label("Orientation");
        let sides: Vec<(bool, String)> = [false, true]
            .iter()
            .map(|l| (*l, CommandId::PageLandscape(*l).label().to_owned()))
            .collect();
        let mut landscape = page.landscape;
        combo(ui, theme, "page-orientation", &mut landscape, &sides);
        if landscape != page.landscape {
            cmds.push(CommandId::PageLandscape(landscape));
        }
        ui.end_row();

        ui.label("Margins")
            .on_hover_text("The same on all four sides");
        let mut mm = page.margin_mm.round();
        let (lo, hi) = MARGIN_RANGE_MM;
        let drag = egui::DragValue::new(&mut mm).range(lo..=hi).speed(0.25);
        if widgets::number_field(ui, theme, drag, "mm").changed() {
            cmds.push(CommandId::PageMarginMm(mm.round() as u8));
        }
        ui.end_row();

        background(ui, theme, page, edits);
    });
    ui.add_space(4.0);
    print_background(ui, theme, page, edits);

    ui.add_space(10.0);
    heading(ui, state, "RESULTS");
    widgets::form(ui, "worksheet-units", |ui| {
        ui.label("Unit system");
        let systems: Vec<(UnitSystem, String)> = UnitSystem::ALL
            .iter()
            .map(|s| (*s, s.label().to_owned()))
            .collect();
        let current = sheet.doc.unit_system();
        let mut chosen = current;
        combo(ui, theme, "worksheet-unit-system", &mut chosen, &systems);
        if chosen != current {
            cmds.push(unit_command(chosen));
        }
        ui.end_row();

        results(ui, theme, sheet.doc.result_defaults(), edits);
    });
    ui.add_space(4.0);
    if widgets::secondary_button(ui, theme, "Units...")
        .on_hover_text("Define your own units")
        .clicked()
    {
        cmds.push(CommandId::UnitsManage);
    }

    ui.add_space(10.0);
    let own = |h: HeaderFooter| Edit::SetHeaders(Box::new(h));
    headers(ui, state, "hf", sheet.doc.headers(), &own, edits);
}

fn heading(ui: &mut Ui, state: &AppState, text: &str) {
    ui.label(
        RichText::new(text)
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
    ui.add_space(2.0);
}

/// The default notation and decimals results are shown with: the rows of the results grid.
/// A math block can override either on its Math tab.
fn results(ui: &mut egui::Ui, theme: &Theme, now: &ResultFormat, edits: &mut Vec<CanvasCmd>) {
    let mut set = |next: ResultFormat| {
        edits.push(CanvasCmd::Edit(Edit::SetResultDefaults(next)));
        edits.push(CanvasCmd::Seal);
    };
    ui.label("Notation");
    let options: Vec<(Notation, String)> = [
        Notation::General,
        Notation::Scientific,
        Notation::Engineering,
    ]
    .into_iter()
    .map(|n| (n, super::math_panel::notation_label(n).to_owned()))
    .collect();
    let current = now.notation();
    let mut chosen = current;
    combo(ui, theme, "worksheet-notation", &mut chosen, &options);
    if chosen != current {
        // Plain numbers are what a worksheet shows when it sets nothing.
        let own = (chosen != Notation::General).then_some(chosen);
        set(now.clone().with_notation_override(own));
    }
    ui.end_row();

    ui.label("Decimals");
    let mut options = vec![(None, super::math_panel::decimals_label(None))];
    options.extend((0..=MAX_DECIMALS).map(|n| (Some(n), n.to_string())));
    let current = now.decimals();
    let mut chosen = current;
    combo(ui, theme, "worksheet-decimals", &mut chosen, &options);
    if chosen != current {
        set(now.clone().with_decimals(chosen));
    }
    ui.end_row();
}

/// The background rows of the settings grid: a pattern and a paper colour.
fn background(ui: &mut egui::Ui, theme: &Theme, page: PageSetup, edits: &mut Vec<CanvasCmd>) {
    let mut set = |next: PageSetup| {
        edits.push(CanvasCmd::Edit(Edit::SetPageSetup(next)));
        edits.push(CanvasCmd::Seal);
    };
    ui.label("Background");
    let patterns: Vec<(Background, String)> = Background::ALL
        .iter()
        .map(|b| (*b, b.label().to_owned()))
        .collect();
    let mut pattern = page.background;
    combo(ui, theme, "page-background", &mut pattern, &patterns);
    if pattern != page.background {
        set(PageSetup {
            background: pattern,
            ..page
        });
    }
    ui.end_row();

    ui.label("Paper colour");
    let tints: Vec<(Tint, String)> = Tint::ALL
        .iter()
        .map(|t| (*t, t.label().to_owned()))
        .collect();
    let mut tint = page.tint;
    combo(ui, theme, "page-tint", &mut tint, &tints);
    if tint != page.tint {
        set(PageSetup { tint, ..page });
    }
    ui.end_row();
}

/// Whether exports keep the background.
fn print_background(ui: &mut egui::Ui, theme: &Theme, page: PageSetup, edits: &mut Vec<CanvasCmd>) {
    let mut print = page.print_background;
    if widgets::checkbox(
        ui,
        theme,
        &mut print,
        "Include the background when exporting",
    )
    .changed()
    {
        edits.push(CanvasCmd::Edit(Edit::SetPageSetup(PageSetup {
            print_background: print,
            ..page
        })));
        edits.push(CanvasCmd::Seal);
    }
}

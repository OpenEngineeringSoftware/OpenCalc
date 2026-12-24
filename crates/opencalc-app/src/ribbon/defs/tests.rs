use super::*;
use std::collections::HashSet;

fn ordinary(r: &Ribbon) -> Vec<&Tab> {
    r.tabs.iter().filter(|t| t.context.is_none()).collect()
}

fn all_items(r: &Ribbon) -> Vec<&Item> {
    items_of(r.tabs.iter().collect())
}

fn items_of(tabs: Vec<&Tab>) -> Vec<&Item> {
    let mut v = Vec::new();
    for p in tabs.into_iter().flat_map(|t| &t.panels) {
        v.extend(p.extra.iter());
        for c in &p.columns {
            match c {
                Column::Large(i) => v.push(i),
                Column::Stack(is) | Column::Checks(is) => v.extend(is.iter()),
                Column::Custom(_) => {}
            }
        }
    }
    v
}

fn panel_titles(tab: &str) -> Vec<&'static str> {
    let r = opencalc_ribbon();
    let tab = r.tabs.iter().find(|t| t.title == tab).expect(tab);
    tab.panels.iter().map(|p| p.title).collect()
}

#[test]
fn the_tabs_are_organised_by_task_and_the_contextual_ones_by_kind() {
    let r = opencalc_ribbon();
    let titles: Vec<_> = ordinary(&r).iter().map(|t| t.title).collect();
    assert_eq!(
        titles,
        [
            "Home",
            "Insert",
            "Draw",
            "Calculate",
            "Page",
            "View",
            "Help"
        ]
    );
    let contexts: Vec<_> = r.tabs.iter().filter_map(|t| t.context).collect();
    assert_eq!(
        contexts,
        [
            Context::Math,
            Context::Text,
            Context::Shape,
            Context::Plot,
            Context::Table,
            Context::Picture,
            Context::DataBox,
            Context::Master
        ]
    );
}

#[test]
fn the_panels_are_as_documented_in_the_ribbon_map() {
    assert_eq!(
        panel_titles("Home"),
        ["Clipboard", "Regions", "Edit", "Arrange"]
    );
    assert_eq!(
        panel_titles("Insert"),
        ["Regions", "Data", "Objects", "Calculation"]
    );
    assert_eq!(panel_titles("Draw"), ["Shapes", "Order"]);
    assert_eq!(
        panel_titles("Calculate"),
        ["Calculation", "Check", "Units", "Results"]
    );
    assert_eq!(
        panel_titles("Page"),
        ["Page setup", "Background", "Pages", "Master", "Document"]
    );
    assert_eq!(panel_titles("View"), ["Zoom", "Show", "Panes"]);
    assert_eq!(panel_titles("Help"), ["Help"]);
    assert_eq!(
        panel_titles("Math"),
        ["Result", "Symbols", "Functions", "Region"]
    );
    assert_eq!(
        panel_titles("Text"),
        ["Font", "Paragraph", "Region", "Field"]
    );
    assert_eq!(
        panel_titles("Plot"),
        ["Plot", "Series", "Series style", "Axes", "Show"]
    );
}

/// A tab with one control is a sign the ribbon is badly divided: every ordinary
/// tab holds at least four controls in at least two groups, except Help.
#[test]
fn no_ordinary_tab_is_nearly_empty() {
    let r = opencalc_ribbon();
    for tab in ordinary(&r).into_iter().filter(|t| t.title != "Help") {
        let customs = tab
            .panels
            .iter()
            .flat_map(|p| &p.columns)
            .filter(|c| matches!(c, Column::Custom(_)))
            .count();
        let count = items_of(vec![tab]).len() + customs;
        assert!(count >= 4, "{} has only {count} controls", tab.title);
        assert!(tab.panels.len() >= 2, "{} has one group", tab.title);
    }
}

/// Every tab, drawn for real, must fit the narrowest window the program allows.
#[test]
fn every_tab_fits_the_smallest_window() {
    use crate::ribbon::{CommandSource, NoControls, RibbonState};
    use eframe::egui;
    struct All;
    impl CommandSource for All {
        fn is_enabled(&self, _: CommandId) -> bool {
            true
        }
        fn shortcut_text(&self, _: CommandId) -> Option<String> {
            None
        }
    }
    let ribbon = opencalc_ribbon();
    let theme = crate::theme::Theme::paper();
    let ctx = egui::Context::default();
    for tab in 0..ribbon.tabs.len() {
        let mut width = 0.0;
        let mut state = RibbonState {
            active_tab: tab,
            contexts: ribbon.tabs[tab].context.into_iter().collect(),
            ..Default::default()
        };
        // Two frames: the first lays text out, the second has settled.
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(3000.0, 400.0),
                )),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    width = ribbon
                        .show(ui, &theme, &mut state, &All, &mut NoControls)
                        .width;
                });
            });
        }
        // The ribbon sits inside 6 px margins on each side.
        let room = crate::MIN_WIDTH - 12.0;
        assert!(
            width <= room,
            "the {} tab needs {width:.0} px; the smallest window leaves {room:.0}",
            ribbon.tabs[tab].title
        );
    }
}

/// A command sits on one ordinary tab at most; a contextual tab may repeat one that the
/// selection needs close at hand (the draw order on the Shape tab). The one exception: Insert
/// lists every kind of block, so it repeats Math region and Text region from Home.
#[test]
fn a_command_sits_on_one_ordinary_tab_at_most() {
    let r = opencalc_ribbon();
    let mut seen = HashSet::new();
    let on_home_and_insert = [CommandId::InsertMath, CommandId::InsertText];
    for i in items_of(ordinary(&r)) {
        if on_home_and_insert.contains(&i.command) {
            continue;
        }
        assert!(
            seen.insert(i.command),
            "duplicate command id {:?}",
            i.command
        );
    }
}

/// Nothing may exist without a way to reach it: every command is on the
/// ribbon, the application menu or the quick access toolbar, or is raised by a
/// window, a tab, the Home page or a key (listed here).
#[test]
fn every_command_can_be_reached_from_somewhere() {
    use crate::panels::title::QUICK_ACCESS;
    let ribbon = opencalc_ribbon();
    let mut reachable: HashSet<CommandId> = all_items(&ribbon).iter().map(|i| i.command).collect();
    reachable.extend(crate::panels::app_menu::commands());
    reachable.extend(QUICK_ACCESS);
    reachable.extend([
        CommandId::HelpGuide,          // not built yet, so not on the ribbon
        CommandId::FileClose,          // the worksheet tab's close button, Ctrl+W
        CommandId::FileExample,        // the Home page, the File menu
        CommandId::AppMenu,            // the app button, Alt+F
        CommandId::AppMenuClose,       // the File menu: Escape, a click outside
        CommandId::TabHome,            // the Home tab
        CommandId::HelpAboutClose,     // the About window
        CommandId::AppOptionsClose,    // the Options window
        CommandId::AppOptionsDefaults, // the Options window
        CommandId::FileClearRecent,    // the Options window
        CommandId::ThemeNeutral,       // the Options window
        CommandId::ThemeSlate,         // the Options window
        CommandId::DialogSave,         // the unsaved-changes dialog
        CommandId::DialogDiscard,      // the unsaved-changes dialog
        CommandId::DialogCancel,       // the unsaved-changes dialog
        CommandId::UnitsClose,         // the Units window
        CommandId::FindNext,           // the Find pane, F3
        CommandId::FindPrev,           // the Find pane, Shift+F3
        CommandId::FindReplaceOne,     // the Find pane
        CommandId::FindReplaceAll,     // the Find pane
        CommandId::FindClose,          // the Find pane
        CommandId::MatrixClose,        // the Matrix window
        CommandId::LabelClose,         // the Label window
        CommandId::LabelsClose,        // the Labels window
        CommandId::FileTypeRegister,   // the Options window
        CommandId::FileTypeRemove,     // the Options window
        CommandId::HelpShortcutsClose, // the Shortcuts window
        CommandId::DocumentDataClose,  // the Document data window
        CommandId::PlotExplore,        // the Plot tab's Show group (a host control)
        CommandId::FormatBold,         // the Text tab's Font group (a host control), Ctrl+B
        CommandId::FormatItalic,       // the Text tab's Font group, Ctrl+I
        CommandId::FormatUnderline,    // the Text tab's Font group, Ctrl+U
        CommandId::UnitsSi,            // Calculate > Units, the System list (a host control)
        CommandId::UnitsUscs,          // Calculate > Units, the System list
        CommandId::UnitsCgs,           // Calculate > Units, the System list
        CommandId::UnitsDefine,        // Calculate > Units (a host control)
        CommandId::UnitsManage,        // Calculate > Units (a host control)
        CommandId::UnitsDisplayReset,  // Math > Result, the Unit list's Automatic
        CommandId::PageNewMaster,      // Page > Master (a host control)
        CommandId::PageMasterToAll,    // Page > Master (a host control)
        CommandId::DialogOk,           // the message dialog
        CommandId::DialogRestore,      // the recovery dialog
        CommandId::DialogDropRecovery, // the recovery dialog
        CommandId::DialogExportAnyway, // the out-of-date results dialog
        CommandId::DialogRecalculate,  // the out-of-date results dialog
    ]);
    for command in CommandId::ALL {
        assert!(reachable.contains(command), "{command:?} cannot be reached");
    }
}

#[test]
fn stacks_and_rows_hold_at_most_three_rows() {
    for p in opencalc_ribbon().tabs.iter().flat_map(|t| &t.panels) {
        for c in &p.columns {
            match c {
                Column::Stack(v) | Column::Checks(v) => {
                    assert!(v.len() <= 3, "{}", p.title)
                }
                _ => {}
            }
        }
    }
}

#[test]
fn greek_flyout_commands_are_all_distinct() {
    let r = opencalc_ribbon();
    let symbols = r
        .tabs
        .iter()
        .flat_map(|t| &t.panels)
        .find(|p| p.title == "Symbols")
        .expect("a Symbols panel");
    let ids: HashSet<_> = symbols.extra.iter().map(|i| i.command).collect();
    assert_eq!(ids.len(), 16);
}

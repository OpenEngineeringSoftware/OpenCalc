//! Which commands are available right now, and which are switched on.

use std::collections::HashSet;

use super::keys::shortcut_text;
use super::CommandId;
use crate::ribbon::{CommandSource, Context};

/// What the app is showing, as far as which commands can run.
pub struct CommandContext {
    /// A worksheet (not the Home page) is showing.
    pub has_sheet: bool,
    /// At least one region is selected.
    pub has_selection: bool,
    /// The selection includes a math region (result formats apply to those).
    pub selects_math: bool,
    /// The selection includes a text region (bold and italic apply to those).
    pub selects_text: bool,
    /// Two or more regions are selected (aligning needs a pair).
    pub selects_several: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    /// A math region is open for editing (symbols can be inserted into it).
    pub editing_math: bool,
    /// The page in view (from 1) and the number of pages.
    pub page: (usize, usize),
    /// A page master is being edited: only text, shapes and pictures can be added, and
    /// the page commands have nothing to act on.
    pub in_master: bool,
    /// The kind of block selected, when the selection is one kind with settings of its own.
    pub selected: Option<Context>,
}

pub struct Registry {
    /// A worksheet (not the Home page) is showing.
    has_sheet: bool,
    in_master: bool,
    enabled: HashSet<CommandId>,
    active: HashSet<CommandId>,
    /// Whether a symbol can be inserted: a math region is being edited.
    symbols: bool,
    /// The units the selected results can be shown in, and the unit they show.
    unit_choices: Vec<CommandId>,
    unit_face: Option<String>,
}

impl Registry {
    /// `active`: toggle commands currently switched on.
    pub fn new(ctx: &CommandContext, active: &[CommandId]) -> Registry {
        Registry {
            has_sheet: ctx.has_sheet,
            in_master: ctx.in_master,
            enabled: CommandId::ALL
                .iter()
                .copied()
                .filter(|c| c.is_implemented() && available(*c, ctx))
                .collect(),
            active: active.iter().copied().collect(),
            symbols: ctx.editing_math,
            unit_choices: Vec::new(),
            unit_face: None,
        }
    }

    /// The Result unit menu: the units on offer and the one the selection shows.
    pub fn with_unit_menu(mut self, choices: Vec<CommandId>, face: Option<String>) -> Registry {
        self.unit_choices = choices;
        self.unit_face = face;
        self
    }

    /// What a command that cannot run now is waiting for, in words for a tooltip.
    pub fn why_not(&self, command: CommandId) -> Option<&'static str> {
        use CommandId::*;
        if self.allows(command) || !command.is_implemented() {
            return None;
        }
        if !self.has_sheet {
            return Some("Open or create a worksheet first.");
        }
        if self.in_master && not_on_a_master(command) {
            return Some("A master holds only text, shapes and pictures. Close master goes back.");
        }
        match command {
            MasterDone | MasterDelete => Some("No master is being edited."),
            PictureChoose | PictureRemove => Some("Select a picture first."),
            TableRowAdd | TableRowRemove | TableColumnAdd | TableColumnRemove | TableEditCells
            | TableImportCsv | TableExportCsv => Some("Select a table first."),
            PlotExplore => Some("Select a plot first."),
            RegionDelete | EditDuplicate | ClipboardCut | ClipboardCopy | RegionLock
            | RegionTag | FormatBorder | ArrangeToFront | ArrangeForward | ArrangeBackward
            | ArrangeToBack => Some("Select a region first."),
            FormatDecimalsMore | FormatDecimalsLess | UnitsDisplayReset | UnitsShowInMenu => {
                Some("Select a math region first.")
            }
            ArrangeAlignH | ArrangeAlignV => Some("Select two or more regions."),
            FormatBold | FormatItalic | FormatUnderline => Some("Select a text region first."),
            InsertGreek => Some("Edit a math region first."),
            EditUndo => Some("Nothing to undo."),
            EditRedo => Some("Nothing to redo."),
            _ => None,
        }
    }

    /// Whether a command can run. Parameterised commands (tab select and close)
    /// are always available; unimplemented ones never are.
    pub fn allows(&self, command: CommandId) -> bool {
        match command {
            CommandId::SelectSheet(_)
            | CommandId::CloseSheet(_)
            | CommandId::ZoomTo(_)
            | CommandId::PagePaper(_)
            | CommandId::PageLandscape(_)
            | CommandId::PageMarginMm(_)
            | CommandId::OpenRecent(_)
            | CommandId::PinRecent(_)
            | CommandId::ForgetRecent(_)
            | CommandId::GoToFinding(_)
            | CommandId::InsertMatrixSize(..)
            | CommandId::DockShow(_)
            | CommandId::GoToPage(_)
            | CommandId::GoToLabel(_) => true,
            CommandId::InsertSymbol(_) => self.symbols,
            CommandId::UnitsShowIn(_) => self.unit_choices.contains(&command),
            other => self.enabled.contains(&other),
        }
    }
}

/// The context rules: which commands need a worksheet, a selection, or history.
fn available(command: CommandId, ctx: &CommandContext) -> bool {
    use CommandId::*;
    let needs_sheet = matches!(
        command,
        FileClose
            | ClipboardPaste
            | ClipboardCut
            | ClipboardCopy
            | ArrangeSeparate
            | FileExportPdf
            | FileExportPng
            | EditFind
            | EditReplace
            | FindNext
            | FindPrev
            | FindReplaceOne
            | FindReplaceAll
            | UnitsDefine
            | UnitsManage
            | FileSave
            | FileSaveAs
            | FileSaveAsTemplate
            | CalcAll
            | InsertMath
            | InsertText
            | InsertDataBox
            | InsertArea
            | InsertPlot
            | InsertTable
            | PictureChoose
            | TableImportCsv
            | TableExportCsv
            | InsertPicture
            | InsertRectangle
            | InsertEllipse
            | InsertLine
            | InsertTriangle
            | InsertDiamond
            | InsertPolygon
            | ArrangeToFront
            | ArrangeForward
            | ArrangeBackward
            | ArrangeToBack
            | ViewZoomIn
            | ViewZoomOut
            | ViewZoomFit
            | ViewZoom100
            | DocPageAdd
            | DocPageUp
            | DocPageDown
            | DocPageRemove
            | MasterDone
            | MasterDelete
            | PageEditMaster
            | PageNewMaster
            | PageMasterToAll
            | DocumentData
            | ViewProblems
            | ViewNavigation
            | ViewRender
            | ViewWarnings
            | ViewReferences
            | EditUndo
            | EditRedo
            | EditSelectAll
            | EditDuplicate
            | RegionDelete
            | CalcCheck
            | ViewLabels
            | InsertMatrix
            | InsertRange
            | InsertSolveBlock
            | InsertProgram
            | WarnNext
            | WarnPrev
            | FormatBorder
    );
    (ctx.has_sheet || !needs_sheet)
        && (ctx.has_selection
            || !matches!(
                command,
                RegionDelete
                    | EditDuplicate
                    | ClipboardCut
                    | ClipboardCopy
                    | RegionLock
                    | RegionTag
                    | FormatBorder
                    | ArrangeToFront
                    | ArrangeForward
                    | ArrangeBackward
                    | ArrangeToBack
            ))
        && (ctx.selects_math
            || !matches!(
                command,
                FormatDecimalsMore | FormatDecimalsLess | UnitsDisplayReset | UnitsShowInMenu
            ))
        && (ctx.selects_several || !matches!(command, ArrangeAlignH | ArrangeAlignV))
        && (ctx.selects_text || !matches!(command, FormatBold | FormatItalic | FormatUnderline))
        && (ctx.can_undo || command != EditUndo)
        && (ctx.can_redo || command != EditRedo)
        && (ctx.editing_math || command != InsertGreek)
        && (ctx.page.0 > 1 || command != DocPageUp)
        && (ctx.page.0 < ctx.page.1 || command != DocPageDown)
        && (ctx.page.1 > 1 || command != DocPageRemove)
        && (ctx.in_master || !matches!(command, MasterDone | MasterDelete))
        && !(ctx.in_master && not_on_a_master(command))
        && needs_kind(command).is_none_or(|kind| ctx.selected == Some(kind))
}

/// The kind of block a command acts on, for the commands of one contextual tab.
fn needs_kind(command: CommandId) -> Option<Context> {
    use CommandId::*;
    match command {
        PictureChoose | PictureRemove => Some(Context::Picture),
        TableRowAdd | TableRowRemove | TableColumnAdd | TableColumnRemove | TableEditCells
        | TableImportCsv | TableExportCsv => Some(Context::Table),
        PlotExplore => Some(Context::Plot),
        _ => None,
    }
}

/// Commands with nothing to do while a page master is edited: a master holds no
/// calculation, and the pages are not shown.
fn not_on_a_master(command: CommandId) -> bool {
    use CommandId::*;
    matches!(
        command,
        InsertMath
            | InsertArea
            | InsertPlot
            | InsertTable
            | InsertMatrix
            | InsertRange
            | InsertSolveBlock
            | InsertProgram
            | DocPageAdd
            | DocPageUp
            | DocPageDown
            | DocPageRemove
            | PageEditMaster
            | PageNewMaster
            | PageMasterToAll
            | CalcAll
            | CalcCheck
    )
}

impl CommandSource for Registry {
    fn is_enabled(&self, command: CommandId) -> bool {
        self.allows(command)
    }

    fn shortcut_text(&self, command: CommandId) -> Option<String> {
        shortcut_text(command)
    }

    fn is_active(&self, command: CommandId) -> bool {
        self.active.contains(&command)
    }

    fn why_disabled(&self, command: CommandId) -> Option<&'static str> {
        self.why_not(command)
    }

    fn menu(&self, menu: CommandId) -> (Vec<CommandId>, Option<String>) {
        match menu {
            CommandId::UnitsShowInMenu => (self.unit_choices.clone(), self.unit_face.clone()),
            _ => (Vec::new(), None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(has_sheet: bool, has_selection: bool, can_undo: bool, can_redo: bool) -> CommandContext {
        CommandContext {
            has_sheet,
            has_selection,
            selects_math: has_selection,
            selects_text: has_selection,
            selects_several: has_selection,
            can_undo,
            can_redo,
            editing_math: has_sheet,
            page: (2, 3),
            in_master: false,
            selected: None,
        }
    }

    #[test]
    fn page_commands_need_a_page_to_move_to_or_a_page_to_spare() {
        let on = |page| {
            let ctx = CommandContext {
                page,
                ..ctx(true, false, false, false)
            };
            Registry::new(&ctx, &[])
        };
        let only = on((1, 1));
        assert!(only.allows(CommandId::DocPageAdd));
        assert!(
            !only.allows(CommandId::DocPageRemove),
            "the only page stays"
        );
        assert!(!only.allows(CommandId::DocPageUp) && !only.allows(CommandId::DocPageDown));
        let first = on((1, 3));
        assert!(!first.allows(CommandId::DocPageUp) && first.allows(CommandId::DocPageDown));
        let last = on((3, 3));
        assert!(last.allows(CommandId::DocPageUp) && !last.allows(CommandId::DocPageDown));
        assert!(last.allows(CommandId::DocPageRemove));
    }

    #[test]
    fn unimplemented_commands_are_never_enabled() {
        let r = Registry::new(&ctx(true, true, true, true), &[]);
        for c in CommandId::ALL {
            // Done is for a master being edited (see the next test), and a contextual
            // tab's commands need their kind of block selected.
            if !matches!(c, CommandId::MasterDone | CommandId::MasterDelete)
                && needs_kind(*c).is_none()
            {
                assert_eq!(r.allows(*c), c.is_implemented(), "{}", c.name());
            }
        }
        assert!(r.allows(CommandId::InsertSymbol('x')));
    }

    #[test]
    fn editing_a_master_has_done_and_no_calculations_and_the_reason_is_given() {
        let mut c = ctx(true, true, true, true);
        let outside = Registry::new(&c, &[]);
        assert!(!outside.allows(CommandId::MasterDone));
        assert!(outside.allows(CommandId::InsertMath));
        c.in_master = true;
        let inside = Registry::new(&c, &[]);
        assert!(inside.allows(CommandId::MasterDone));
        assert!(inside.allows(CommandId::InsertText));
        assert!(!inside.allows(CommandId::InsertMath));
        assert!(inside
            .why_not(CommandId::InsertMath)
            .unwrap()
            .contains("master"));
    }

    #[test]
    fn symbols_can_only_be_inserted_while_a_math_region_is_being_edited() {
        let mut c = ctx(true, false, false, false);
        c.editing_math = false;
        let r = Registry::new(&c, &[]);
        assert!(!r.allows(CommandId::InsertSymbol('x')));
        assert!(!r.allows(CommandId::InsertGreek));
        c.editing_math = true;
        let r = Registry::new(&c, &[]);
        assert!(r.allows(CommandId::InsertSymbol('x')) && r.allows(CommandId::InsertGreek));
    }

    #[test]
    fn sheet_commands_are_disabled_on_the_home_page() {
        let r = Registry::new(&ctx(false, false, false, false), &[]);
        for c in [
            CommandId::InsertMath,
            CommandId::ViewZoomIn,
            CommandId::CalcAll,
            CommandId::FileClose,
        ] {
            assert!(!r.allows(c), "{}", c.name());
        }
        assert!(r.allows(CommandId::FileNew));
        assert!(r.allows(CommandId::HelpAbout));
    }

    #[test]
    fn delete_needs_a_selection_and_undo_redo_need_history() {
        let none = Registry::new(&ctx(true, false, false, false), &[]);
        assert!(!none.allows(CommandId::RegionDelete));
        assert!(!none.allows(CommandId::EditUndo) && !none.allows(CommandId::EditRedo));
        let some = Registry::new(&ctx(true, true, true, false), &[]);
        assert!(some.allows(CommandId::RegionDelete) && some.allows(CommandId::EditUndo));
        assert!(!some.allows(CommandId::EditRedo));
        let home = Registry::new(&ctx(false, true, true, true), &[]);
        assert!(!home.allows(CommandId::EditUndo), "never on the Home page");
    }

    #[test]
    fn tab_commands_are_always_available() {
        let r = Registry::new(&ctx(false, false, false, false), &[]);
        assert!(r.allows(CommandId::SelectSheet(7)) && r.allows(CommandId::CloseSheet(0)));
    }

    #[test]
    fn active_toggles_and_shortcut_text_come_through_the_command_source() {
        let r = Registry::new(&ctx(true, false, false, false), &[CommandId::ViewGrid]);
        assert!(r.is_active(CommandId::ViewGrid) && !r.is_active(CommandId::ViewSnap));
        assert_eq!(
            r.shortcut_text(CommandId::EditUndo).as_deref(),
            Some("Ctrl+Z")
        );
    }
}

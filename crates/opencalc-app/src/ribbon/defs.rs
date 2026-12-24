//! The OpenCalc ribbon as data (`docs/RIBBON_MAP.md`, `docs/UI_STRUCTURE.md`).
//!
//! Items name a command only; their label and icon come from the command table.
//! The ordinary tabs are organised by task (Home, Insert, Draw, Calculate, Page, View,
//! Help). The contextual tabs hold everything one kind of selected block has, and show
//! only while it is selected; the grouping is our own.

use crate::commands::{greek_symbols, CommandId};

use super::{Column, Context, Custom, Item, Panel, Ribbon, Tab};

mod contextual;

fn it(command: CommandId) -> Item {
    Item::of(command)
}

fn panel(title: &'static str, columns: Vec<Column>) -> Panel {
    Panel {
        title,
        columns,
        extra: Vec::new(),
    }
}

fn stack(commands: &[CommandId]) -> Column {
    Column::Stack(commands.iter().map(|c| it(*c)).collect())
}

fn checks(commands: &[CommandId]) -> Column {
    Column::Checks(commands.iter().map(|c| it(*c)).collect())
}

fn large(command: CommandId) -> Column {
    Column::Large(it(command))
}

fn tab(title: &'static str, panels: Vec<Panel>) -> Tab {
    Tab {
        title,
        panels,
        context: None,
    }
}

pub fn opencalc_ribbon() -> Ribbon {
    let mut tabs = vec![
        home(),
        insert(),
        draw(),
        calculate(),
        page(),
        view(),
        help(),
    ];
    tabs.extend(contextual::tabs());
    Ribbon { tabs }
}

/// The two everyday blocks: on Home, and first on Insert.
fn regions() -> Panel {
    panel(
        "Regions",
        vec![large(CommandId::InsertMath), large(CommandId::InsertText)],
    )
}

/// Everyday work: the clipboard, new blocks, finding, and arranging and looking after
/// blocks. Nothing here is rare, so it is the tab the program opens on.
fn home() -> Tab {
    tab(
        "Home",
        vec![
            panel(
                "Clipboard",
                vec![
                    large(CommandId::ClipboardPaste),
                    stack(&[
                        CommandId::ClipboardCut,
                        CommandId::ClipboardCopy,
                        CommandId::EditDuplicate,
                    ]),
                ],
            ),
            regions(),
            panel(
                "Edit",
                vec![stack(&[
                    CommandId::EditFind,
                    CommandId::EditReplace,
                    CommandId::EditSelectAll,
                ])],
            ),
            panel(
                "Arrange",
                vec![
                    stack(&[
                        CommandId::ArrangeAlignH,
                        CommandId::ArrangeAlignV,
                        CommandId::ArrangeSeparate,
                    ]),
                    stack(&[
                        CommandId::RegionLock,
                        CommandId::RegionTag,
                        CommandId::RegionDelete,
                    ]),
                ],
            ),
        ],
    )
}

/// Everything that can be added to a worksheet besides shapes: maths and text, data,
/// graphics and the calculation blocks.
fn insert() -> Tab {
    tab(
        "Insert",
        vec![
            regions(),
            panel(
                "Data",
                vec![
                    large(CommandId::InsertMatrix),
                    large(CommandId::InsertRange),
                    large(CommandId::InsertTable),
                ],
            ),
            panel(
                "Objects",
                vec![
                    large(CommandId::InsertPlot),
                    large(CommandId::InsertPicture),
                    large(CommandId::InsertDataBox),
                    large(CommandId::InsertArea),
                ],
            ),
            panel(
                "Calculation",
                vec![
                    large(CommandId::InsertSolveBlock),
                    large(CommandId::InsertProgram),
                    large(CommandId::ViewFunctions),
                ],
            ),
        ],
    )
}

/// Drawing: the shapes, picked from a compact grid, and the order they are painted in.
fn draw() -> Tab {
    tab(
        "Draw",
        vec![
            panel(
                "Shapes",
                vec![
                    stack(&[
                        CommandId::InsertRectangle,
                        CommandId::InsertEllipse,
                        CommandId::InsertLine,
                    ]),
                    stack(&[
                        CommandId::InsertTriangle,
                        CommandId::InsertDiamond,
                        CommandId::InsertPolygon,
                    ]),
                ],
            ),
            order(),
        ],
    )
}

/// The draw order commands: on Draw, and on the Shape tab where a shape needs them.
fn order() -> Panel {
    panel(
        "Order",
        vec![
            stack(&[CommandId::ArrangeToFront, CommandId::ArrangeForward]),
            stack(&[CommandId::ArrangeBackward, CommandId::ArrangeToBack]),
        ],
    )
}

/// The worksheet as a calculation: when it runs, whether it is right, its units, and how
/// results are shown unless a block says otherwise.
fn calculate() -> Tab {
    tab(
        "Calculate",
        vec![
            panel(
                "Calculation",
                vec![large(CommandId::CalcAll), stack(&[CommandId::CalcAuto])],
            ),
            panel(
                "Check",
                vec![
                    large(CommandId::CalcCheck),
                    stack(&[CommandId::WarnNext, CommandId::WarnPrev]),
                ],
            ),
            panel("Units", vec![Column::Custom(Custom::WorksheetUnits)]),
            panel("Results", vec![Column::Custom(Custom::WorksheetResults)]),
        ],
    )
}

/// The printed page: paper, background, the pages themselves, their masters, and the
/// document data that fills the masters' title blocks.
fn page() -> Tab {
    tab(
        "Page",
        vec![
            panel("Page setup", vec![Column::Custom(Custom::PageSetup)]),
            panel("Background", vec![Column::Custom(Custom::PageBackground)]),
            panel(
                "Pages",
                vec![
                    large(CommandId::DocPageAdd),
                    stack(&[
                        CommandId::DocPageUp,
                        CommandId::DocPageDown,
                        CommandId::DocPageRemove,
                    ]),
                ],
            ),
            panel(
                "Master",
                vec![
                    Column::Custom(Custom::PageMaster),
                    large(CommandId::PageEditMaster),
                ],
            ),
            panel("Document", vec![large(CommandId::DocumentData)]),
        ],
    )
}

/// How the worksheet is shown: zoom, what is drawn on it, and the panes.
fn view() -> Tab {
    tab(
        "View",
        vec![
            panel(
                "Zoom",
                vec![
                    stack(&[CommandId::ViewZoomIn, CommandId::ViewZoomOut]),
                    stack(&[CommandId::ViewZoomFit, CommandId::ViewZoom100]),
                ],
            ),
            panel(
                "Show",
                vec![
                    checks(&[
                        CommandId::ViewRender,
                        CommandId::ViewGrid,
                        CommandId::ViewSnap,
                    ]),
                    checks(&[
                        CommandId::ViewLabels,
                        CommandId::ViewWarnings,
                        CommandId::ViewReferences,
                    ]),
                ],
            ),
            panel(
                "Panes",
                vec![
                    large(CommandId::ViewNavigation),
                    large(CommandId::ViewProblems),
                    stack(&[CommandId::ViewResetLayout]),
                ],
            ),
        ],
    )
}

fn help() -> Tab {
    tab(
        "Help",
        vec![panel(
            "Help",
            vec![large(CommandId::HelpShortcuts), large(CommandId::HelpAbout)],
        )],
    )
}

/// The Greek letters, for the Symbols flyout of the Math tab.
fn greek() -> Vec<Item> {
    greek_symbols()
        .map(|c| it(CommandId::InsertSymbol(c)))
        .collect()
}

#[cfg(test)]
mod tests;

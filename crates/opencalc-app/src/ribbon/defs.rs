//! The OpenCalc ribbon as data (`docs/RIBBON_MAP.md`, `docs/UI_STRUCTURE.md`).
//!
//! Items name a command only; their label and icon come from the command table.
//! The ordinary tabs are organised by task (Home, Insert, Draw, Page, Worksheet, View,
//! Help). The contextual tabs hold everything one kind of selected block has, and show
//! only while it is selected; the grouping is our own.

use crate::commands::{greek_symbols, CommandId};

use super::{Cell, Column, Context, Custom, Item, Panel, Ribbon, Split, Tab};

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
        page(),
        worksheet(),
        view(),
        help(),
    ];
    tabs.extend(contextual::tabs());
    Ribbon { tabs }
}

/// Everyday work: the clipboard, new blocks, finding, block housekeeping and
/// calculating. Nothing here is rare, so it is the tab the program opens on.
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
            panel(
                "Regions",
                vec![large(CommandId::InsertMath), large(CommandId::InsertText)],
            ),
            panel(
                "Edit",
                vec![stack(&[
                    CommandId::EditFind,
                    CommandId::EditReplace,
                    CommandId::EditSelectAll,
                ])],
            ),
            panel(
                "Region",
                vec![stack(&[
                    CommandId::RegionDelete,
                    CommandId::RegionLock,
                    CommandId::RegionTag,
                ])],
            ),
            panel(
                "Calculate",
                vec![large(CommandId::CalcAll), stack(&[CommandId::CalcAuto])],
            ),
            panel(
                "Check",
                vec![
                    large(CommandId::CalcCheck),
                    stack(&[CommandId::WarnNext, CommandId::WarnPrev]),
                ],
            ),
        ],
    )
}

/// Things that are added to a worksheet besides plain maths and text: data,
/// graphics, programs and functions.
fn insert() -> Tab {
    tab(
        "Insert",
        vec![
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
                    large(CommandId::InsertArea),
                    large(CommandId::InsertDataBox),
                ],
            ),
            panel(
                "Programming",
                vec![
                    large(CommandId::InsertSolveBlock),
                    large(CommandId::InsertProgram),
                ],
            ),
            panel("Functions", vec![large(CommandId::ViewFunctions)]),
        ],
    )
}

/// Drawing and laying out: shapes, the order they are painted in, and aligning
/// regions.
fn draw() -> Tab {
    tab(
        "Draw",
        vec![
            panel(
                "Shapes",
                vec![
                    large(CommandId::InsertRectangle),
                    large(CommandId::InsertEllipse),
                    large(CommandId::InsertLine),
                    large(CommandId::InsertTriangle),
                    large(CommandId::InsertDiamond),
                    large(CommandId::InsertPolygon),
                ],
            ),
            order(),
            panel(
                "Align",
                vec![stack(&[
                    CommandId::ArrangeAlignH,
                    CommandId::ArrangeAlignV,
                    CommandId::ArrangeSeparate,
                ])],
            ),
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

/// The printed page: paper, background, the pages themselves and their masters.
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
                    stack(&[CommandId::PageNewMaster, CommandId::PageMasterToAll]),
                ],
            ),
        ],
    )
}

/// The worksheet as a calculation: its units, how results are shown unless a block says
/// otherwise, its own units, and the data that describes the document.
fn worksheet() -> Tab {
    tab(
        "Worksheet",
        vec![
            panel(
                "Unit system",
                vec![Column::LargeSplit(Split {
                    label: None,
                    items: vec![
                        it(CommandId::UnitsSi),
                        it(CommandId::UnitsUscs),
                        it(CommandId::UnitsCgs),
                    ],
                })],
            ),
            panel("Results", vec![Column::Custom(Custom::WorksheetResults)]),
            panel(
                "Custom units",
                vec![stack(&[CommandId::UnitsDefine, CommandId::UnitsManage])],
            ),
            panel("Document", vec![large(CommandId::DocumentData)]),
        ],
    )
}

/// How the worksheet is shown: zoom, Draft or Print view, guides and panes.
fn view() -> Tab {
    tab(
        "View",
        vec![
            panel(
                "Zoom",
                vec![
                    stack(&[
                        CommandId::ViewZoomIn,
                        CommandId::ViewZoomOut,
                        CommandId::ViewZoomFit,
                    ]),
                    stack(&[CommandId::ViewZoom100]),
                ],
            ),
            panel("Mode", vec![large(CommandId::ViewRender)]),
            panel(
                "Show",
                vec![
                    stack(&[
                        CommandId::ViewGrid,
                        CommandId::ViewSnap,
                        CommandId::ViewLabels,
                    ]),
                    stack(&[CommandId::ViewWarnings, CommandId::ViewReferences]),
                ],
            ),
            panel(
                "Panes",
                vec![
                    large(CommandId::ViewNavigation),
                    large(CommandId::ViewProblems),
                    large(CommandId::ViewResetLayout),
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

/// A Rows column with one run-time menu.
fn menu(menu: CommandId, first: CommandId) -> Column {
    Column::Rows(vec![vec![Cell::Menu {
        menu: it(menu),
        first: it(first),
    }]])
}

#[cfg(test)]
mod tests;

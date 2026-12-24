//! The contextual tabs: one per kind of selected block, and one for the page master being
//! edited. Each holds everything that kind has, so its settings are found in one place.

use super::{greek, large, order, panel, stack, Column, Context, Custom, Panel, Tab};
use crate::commands::CommandId;

fn contextual(context: Context, title: &'static str, panels: Vec<Panel>) -> Tab {
    Tab {
        title,
        panels,
        context: Some(context),
    }
}

fn custom(title: &'static str, which: Custom) -> Panel {
    panel(title, vec![Column::Custom(which)])
}

pub(super) fn tabs() -> Vec<Tab> {
    vec![
        math(),
        text(),
        shape(),
        plot(),
        table(),
        picture(),
        data_box(),
        master(),
    ]
}

/// How a result is shown (notation, decimals, unit), symbols to type, functions, and the
/// region's border, lock and tag.
fn math() -> Tab {
    contextual(
        Context::Math,
        "Math",
        vec![
            panel(
                "Result",
                vec![
                    Column::Custom(Custom::MathResult),
                    stack(&[CommandId::FormatDecimalsMore, CommandId::FormatDecimalsLess]),
                ],
            ),
            Panel {
                title: "Symbols",
                columns: vec![large(CommandId::InsertGreek)],
                extra: greek(),
            },
            panel("Functions", vec![large(CommandId::ViewFunctions)]),
            panel(
                "Region",
                vec![stack(&[
                    CommandId::FormatBorder,
                    CommandId::RegionLock,
                    CommandId::RegionTag,
                ])],
            ),
        ],
    )
}

fn text() -> Tab {
    contextual(
        Context::Text,
        "Text",
        vec![
            custom("Font", Custom::TextFont),
            custom("Paragraph", Custom::TextParagraph),
            panel(
                "Region",
                vec![
                    Column::Custom(Custom::TextBlock),
                    large(CommandId::FormatBorder),
                ],
            ),
            custom("Field", Custom::TextValue),
        ],
    )
}

fn shape() -> Tab {
    contextual(
        Context::Shape,
        "Shape",
        vec![
            custom("Shape", Custom::ShapeKind),
            custom("Style", Custom::ShapeStyle),
            custom("Arrows", Custom::ShapeArrows),
            order(),
        ],
    )
}

fn plot() -> Tab {
    contextual(
        Context::Plot,
        "Plot",
        vec![
            custom("Plot", Custom::PlotData),
            custom("Series", Custom::PlotSeries),
            custom("Series style", Custom::PlotStyle),
            custom("Axes", Custom::PlotAxes),
            custom("Show", Custom::PlotShow),
        ],
    )
}

fn table() -> Tab {
    contextual(
        Context::Table,
        "Table",
        vec![
            custom("Table", Custom::TableName),
            panel(
                "Cells",
                vec![
                    large(CommandId::TableEditCells),
                    stack(&[CommandId::TableRowAdd, CommandId::TableRowRemove]),
                    stack(&[CommandId::TableColumnAdd, CommandId::TableColumnRemove]),
                ],
            ),
            custom("Column", Custom::TableColumn),
            panel(
                "CSV",
                vec![stack(&[
                    CommandId::TableImportCsv,
                    CommandId::TableExportCsv,
                ])],
            ),
        ],
    )
}

fn picture() -> Tab {
    contextual(
        Context::Picture,
        "Picture",
        vec![
            panel(
                "Image",
                vec![
                    large(CommandId::PictureChoose),
                    large(CommandId::PictureRemove),
                ],
            ),
            custom("Description", Custom::PictureAlt),
        ],
    )
}

fn data_box() -> Tab {
    contextual(
        Context::DataBox,
        "Data box",
        vec![
            custom("Data", Custom::DataBoxData),
            custom("Label", Custom::DataBoxLabel),
            custom("Paragraph", Custom::TextParagraph),
            custom("Region", Custom::TextBlock),
        ],
    )
}

fn master() -> Tab {
    contextual(
        Context::Master,
        "Master",
        vec![
            custom("Master", Custom::MasterName),
            panel(
                "Close",
                vec![
                    large(CommandId::MasterDone),
                    stack(&[CommandId::MasterDelete]),
                ],
            ),
        ],
    )
}

//! Data-driven ribbon (spec section 4.8, `docs/UI_STRUCTURE.md`).
//!
//! The ribbon is declared as data. Each item names a command ID; enabled
//! state, active state and shortcut text come from a [`CommandSource`], so
//! nothing is defined twice. The ribbon never runs commands itself: it reports
//! the clicked ID and the caller handles it.
//!
//! Besides the ordinary tabs there are contextual tabs, one per kind of selected
//! block ([`Context`]): they show only while that kind is selected, and the ribbon
//! switches to them as the selection changes ([`Ribbon::follow`]). Settings with a
//! value (a drop-down, a field, a colour) are [`Custom`] columns: the ribbon gives
//! them a fixed space and a [`ControlHost`] draws them.

mod cells;
mod flyout;
mod follow;
mod show;
pub mod widgets;

pub mod defs;

use std::collections::HashMap;

use crate::commands::CommandId;

pub struct Item {
    pub command: CommandId,
    /// Copied from the command table when the item is built, so a label and icon
    /// are defined once (rule R5).
    pub label: &'static str,
    pub icon: char,
}

impl Item {
    pub fn of(command: CommandId) -> Item {
        Item {
            command,
            label: command.label(),
            icon: command.icon(),
        }
    }
}

pub struct Split {
    /// A fixed label overrides the label of the last pick.
    pub label: Option<&'static str>,
    pub items: Vec<Item>,
}

pub enum Cell {
    /// A drop-down whose items come from the command source when it opens; the
    /// face reads what is chosen now. `first` is always listed first.
    Menu { menu: Item, first: Item },
}

pub enum Column {
    /// Big icon over a two-line label.
    Large(Item),
    /// The icon runs the last pick; the label opens the list.
    LargeSplit(Split),
    /// Up to three small icon and label rows.
    Stack(Vec<Item>),
    /// Up to three rows of small cells.
    Rows(Vec<Vec<Cell>>),
    /// Controls that hold a value, drawn by the [`ControlHost`] in a fixed width.
    Custom(Custom),
}

/// A block of value-holding controls on a contextual or ordinary tab. The host
/// decides what each draws; the ribbon only gives it [`Custom::width`] by the
/// ribbon's height, so the ribbon does not shift as the selection changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Custom {
    /// Notation, decimals: how the selected results are shown.
    MathResult,
    /// Size, bold, italic, underline, colour.
    TextFont,
    /// Alignment across and down, and what a long line does.
    TextParagraph,
    /// Fill, and a set height.
    TextBlock,
    /// Put a calculated value or a piece of document data into the text.
    TextValue,
    /// The kind of shape, and its corners or sides.
    ShapeKind,
    /// Fill, outline colour, line width and dashes.
    ShapeStyle,
    /// The heads at each end of a line.
    ShapeArrows,
    /// Plot type, title, x values.
    PlotData,
    /// Which series, its values and legend name.
    PlotSeries,
    /// How the chosen series is drawn.
    PlotStyle,
    /// Axis captions and limits.
    PlotAxes,
    /// Grid, legend, log axes.
    PlotShow,
    /// The table's name.
    TableName,
    /// Heading and unit of the column being edited.
    TableColumn,
    /// The picture's description.
    PictureAlt,
    /// Which document data a data box shows, and its value.
    DataBoxData,
    /// The label beside a data box and its width.
    DataBoxLabel,
    /// Paper size, orientation, margins.
    PageSetup,
    /// Background pattern, paper colour, printing it.
    PageBackground,
    /// Which master the page in view uses.
    PageMaster,
    /// The worksheet's default notation and decimals.
    WorksheetResults,
    /// The name of the master being edited, and how many pages use it.
    MasterName,
}

impl Custom {
    /// The width the block is given, in points.
    pub fn width(self) -> f32 {
        match self {
            Custom::MathResult => 240.0,
            Custom::TextFont => 150.0,
            Custom::TextParagraph => 164.0,
            Custom::TextBlock => 150.0,
            Custom::TextValue => 150.0,
            Custom::ShapeKind => 150.0,
            Custom::ShapeStyle => 236.0,
            Custom::ShapeArrows => 150.0,
            Custom::PlotData => 180.0,
            Custom::PlotSeries => 180.0,
            Custom::PlotStyle => 170.0,
            Custom::PlotAxes => 150.0,
            Custom::PlotShow => 110.0,
            Custom::TableName => 180.0,
            Custom::TableColumn => 180.0,
            Custom::PictureAlt => 260.0,
            Custom::DataBoxData => 210.0,
            Custom::DataBoxLabel => 170.0,
            Custom::PageSetup => 160.0,
            Custom::PageBackground => 176.0,
            Custom::PageMaster => 136.0,
            Custom::WorksheetResults => 176.0,
            Custom::MasterName => 190.0,
        }
    }
}

/// Draws the [`Custom`] columns. Implemented by the app, which knows the selection.
pub trait ControlHost {
    fn draw(&mut self, ui: &mut eframe::egui::Ui, theme: &crate::theme::Theme, which: Custom);
}

/// A host that draws nothing but takes the space: for laying the ribbon out in tests.
#[cfg(test)]
pub struct NoControls;

#[cfg(test)]
impl ControlHost for NoControls {
    fn draw(&mut self, ui: &mut eframe::egui::Ui, _: &crate::theme::Theme, which: Custom) {
        ui.allocate_space(eframe::egui::vec2(which.width(), widgets::LARGE_H));
    }
}

/// What a contextual tab is about: a kind of selected block, or the page master being
/// edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Context {
    Math,
    Text,
    Shape,
    Plot,
    Table,
    Picture,
    DataBox,
    Master,
}

pub struct Panel {
    pub title: &'static str,
    pub columns: Vec<Column>,
    /// Items shown in the flyout opened by the arrow beside the title.
    pub extra: Vec<Item>,
}

pub struct Tab {
    pub title: &'static str,
    pub panels: Vec<Panel>,
    /// Set for a contextual tab: it shows only while this is current.
    pub context: Option<Context>,
}

pub struct Ribbon {
    pub tabs: Vec<Tab>,
}

/// UI state kept beside the ribbon.
#[derive(Default)]
pub struct RibbonState {
    /// Index into [`Ribbon::tabs`] (ordinary and contextual alike).
    pub active_tab: usize,
    /// (tab, panel) of the open flyout.
    pub open_panel: Option<(usize, usize)>,
    /// Last item picked from each split, by the split's first command.
    pub split_picks: HashMap<CommandId, CommandId>,
    /// The contexts that are current: their tabs show.
    pub contexts: Vec<Context>,
    /// The ordinary tab to go back to when the contextual tabs go away.
    pub before: Option<usize>,
}

/// What the ribbon needs from the command registry.
pub trait CommandSource {
    /// Unknown commands are not enabled.
    fn is_enabled(&self, command: CommandId) -> bool;
    fn shortcut_text(&self, command: CommandId) -> Option<String>;
    fn is_active(&self, _command: CommandId) -> bool {
        false
    }
    /// Why a command that is not enabled cannot run now, for its tooltip.
    fn why_disabled(&self, _command: CommandId) -> Option<&'static str> {
        None
    }
    /// A menu filled at run time: its items, and the text on its face (else its
    /// own label).
    fn menu(&self, _menu: CommandId) -> (Vec<CommandId>, Option<String>) {
        (Vec::new(), None)
    }
}

#[derive(Default)]
pub struct RibbonOutput {
    pub clicked: Option<CommandId>,
    /// How wide the drawn tab is, to test that it fits the narrowest window.
    #[cfg(test)]
    pub width: f32,
}

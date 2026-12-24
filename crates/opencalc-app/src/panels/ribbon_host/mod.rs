//! The ribbon's value-holding controls (`docs/UI_STRUCTURE.md`): the settings of the
//! selected block on its contextual tab, and the page's and worksheet's settings on the Page
//! and Worksheet tabs. Like every panel, the host only reads the app: each change is a
//! command or an edit handed back to the frame.

use eframe::egui::Ui;
use opencalc_core::document::RegionKind;

use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::commands::CommandId;
use crate::ribbon::{Context, ControlHost, Custom};
use crate::theme::Theme;

pub mod data_box;
mod kit;
pub mod math;
pub mod page;
pub mod picture;
pub mod plot;
mod plot_axes;
pub mod shape;
pub mod table;
pub mod text;
mod text_block;

/// Draws the ribbon's custom columns for the worksheet in view.
pub struct Host<'a> {
    pub state: &'a AppState,
    /// For the ribbon commands a group shows among its controls (enabled, lit, tooltip).
    pub registry: &'a crate::commands::Registry,
    pub cmds: &'a mut Vec<CommandId>,
    pub out: &'a mut Vec<CanvasCmd>,
}

impl ControlHost for Host<'_> {
    fn draw(&mut self, ui: &mut Ui, theme: &Theme, which: Custom) {
        let (state, out) = (self.state, &mut *self.out);
        if state.active_sheet().is_none() {
            return;
        }
        match which {
            Custom::MathResult => math::result(ui, state, theme, self.cmds, out),
            Custom::WorksheetResults => math::worksheet(ui, state, theme, out),
            Custom::WorksheetUnits => math::units(ui, state, theme, self.registry, self.cmds),
            Custom::TextFont => text::font(ui, state, theme, self.cmds, out),
            Custom::TextParagraph => text_block::paragraph(ui, state, theme, out),
            Custom::TextBlock => text_block::block(ui, state, theme, out),
            Custom::TextValue => text::value(ui, state, theme, out),
            Custom::ShapeKind => shape::kind(ui, state, theme, out),
            Custom::ShapeStyle => shape::style(ui, state, theme, out),
            Custom::ShapeArrows => shape::arrows(ui, state, theme, out),
            Custom::PlotData => plot::data(ui, state, theme, out),
            Custom::PlotSeries => plot::series(ui, state, theme, out),
            Custom::PlotStyle => plot::style(ui, state, theme, out),
            Custom::PlotAxes => plot_axes::axes(ui, state, theme, out),
            Custom::PlotShow => plot_axes::show(ui, state, theme, self.cmds, out),
            Custom::TableName => table::name(ui, state, theme, out),
            Custom::TableColumn => table::column(ui, state, theme, out),
            Custom::PictureAlt => picture::alt(ui, state, theme, out),
            Custom::DataBoxData => data_box::data(ui, state, theme, self.cmds, out),
            Custom::DataBoxLabel => data_box::label(ui, state, theme, out),
            Custom::PageSetup => page::setup(ui, state, theme, self.cmds),
            Custom::PageBackground => page::background(ui, state, theme, out),
            Custom::PageMaster => page::master(ui, state, theme, self.registry, (self.cmds, out)),
            Custom::MasterName => page::master_name(ui, state, theme, out),
        }
    }
}

/// The kind of the selection, when it is one kind with settings of its own: what its
/// contextual tab is.
pub fn selected_kind(state: &AppState) -> Option<Context> {
    let sheet = state.active_sheet()?;
    let selection = &sheet.canvas.selection;
    let first = sheet.doc.region(*selection.first()?)?;
    let kind = match &first.kind {
        RegionKind::Math(_) => Context::Math,
        RegionKind::Text { .. } => Context::Text,
        RegionKind::Shape(_) => Context::Shape,
        RegionKind::Plot(_) => Context::Plot,
        RegionKind::Table(_) => Context::Table,
        RegionKind::Picture(_) => Context::Picture,
        RegionKind::DataBox(_) => Context::DataBox,
        _ => return None,
    };
    // Several of one kind share a tab only where the settings apply to all of them.
    let several = selection.len() > 1;
    let same = selection.iter().all(|id| {
        sheet
            .doc
            .region(*id)
            .is_some_and(|r| std::mem::discriminant(&r.kind) == std::mem::discriminant(&first.kind))
    });
    match kind {
        Context::Math if same && math::selected(state) => Some(kind),
        Context::Text if !several => Some(kind),
        Context::Math | Context::Text => None,
        _ if several => None,
        _ => Some(kind),
    }
}

/// The contexts that are current, most specific first: the selected kind, then the master
/// being edited.
pub fn contexts(state: &AppState) -> Vec<Context> {
    let in_master = state
        .active_sheet()
        .is_some_and(|s| s.master_view.is_some());
    selected_kind(state)
        .into_iter()
        .chain(in_master.then_some(Context::Master))
        .collect()
}

/// The single selected region of the kind `pick` takes, with its id.
pub fn single<'a, T>(
    state: &'a AppState,
    pick: impl Fn(&'a RegionKind) -> Option<&'a T>,
) -> Option<(opencalc_core::document::RegionId, &'a T)> {
    let sheet = state.active_sheet()?;
    let [id] = sheet.canvas.selection.as_slice() else {
        return None;
    };
    Some((*id, pick(&sheet.doc.region(*id)?.kind)?))
}

//! The Problems tab of the right panel: what is wrong, one entry each. Clicking an entry
//! goes to that block; pointing at one outlines the block on the page. It reads the
//! findings and asks for changes by command (R4).

use eframe::egui::{self, Context, Id, RichText, Ui};
use opencalc_core::check::Severity;
use opencalc_core::document::RegionId;

use super::Commands;
use crate::app::AppState;
use crate::commands::CommandId;
use crate::icons;
use crate::theme::type_size;

/// Where the block a row is hovered over is kept for the canvas, which outlines it.
const HOVER: &str = "check-hover";

/// The block the pointer is on in the Problems list, as of the last frame.
pub fn hovered(ctx: &Context) -> Option<RegionId> {
    ctx.data(|d| d.get_temp::<Option<RegionId>>(Id::new(HOVER)))
        .flatten()
}

pub fn point_at(ctx: &Context, id: Option<RegionId>) {
    if hovered(ctx) != id {
        ctx.data_mut(|d| d.insert_temp(Id::new(HOVER), id));
        ctx.request_repaint();
    }
}

/// The list of problems, filling the panel under its tabs.
pub fn body(ui: &mut Ui, state: &AppState, out: &mut Commands) {
    let theme = &state.theme;
    let findings = &state.check.findings;
    let mut over = None;
    if findings.is_empty() {
        ui.label(format!("{} No problems found.", icons::CHECK));
    } else {
        let errors = findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .count();
        let summary = format!("{errors} error(s), {} warning(s)", findings.len() - errors);
        ui.label(RichText::new(summary).color(theme.text_weak));
        ui.add_space(4.0);
        for (i, f) in findings.iter().enumerate().take(500) {
            let colour = match f.severity {
                Severity::Error => theme.error,
                Severity::Warning => theme.warning,
            };
            // A labelled region is named by its label, the source after it.
            let source = f.source.as_deref().unwrap_or("");
            let what = if f.label.is_empty() {
                source.to_owned()
            } else {
                format!("{}  {source}", f.label)
            };
            let line = format!("{}  {what}\n{}", icons::WARNING, f.message);
            let text = RichText::new(line).color(colour).size(type_size::BODY);
            let row = ui.add(egui::Button::new(text).frame(false));
            if row.hovered() {
                over = Some(f.region);
            }
            if row.clicked() {
                out.push(CommandId::GoToFinding(i as u16));
            }
            ui.add_space(2.0);
        }
    }
    point_at(ui.ctx(), over);
}

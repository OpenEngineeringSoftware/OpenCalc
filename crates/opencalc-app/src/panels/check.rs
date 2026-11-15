//! The Problems tab of the right panel: what is wrong, one entry each. Clicking an entry
//! goes to that block; pointing at one outlines the block on the page. It reads the
//! findings and asks for changes by command (R4).

use eframe::egui::{
    self, vec2, Align2, Context, CursorIcon, FontId, Id, Pos2, Response, Sense, Ui,
};
use opencalc_core::check::Severity;
use opencalc_core::document::RegionId;

use super::Commands;
use crate::app::AppState;
use crate::commands::CommandId;
use crate::icons;
use crate::theme::{type_size, Theme};

/// Where the block a row is hovered over is kept for the canvas, which outlines it.
const HOVER: &str = "check-hover";
/// Room each side of a row's contents, and between its icon and its text.
const PAD: f32 = 6.0;
const ICON_WIDTH: f32 = 18.0;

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

/// One problem: its icon centred on its text, which is an optional line naming the block
/// and then what is wrong, wrapping to the width. With `clickable` the whole row is a
/// button that lights up under the pointer.
pub fn row(
    ui: &mut Ui,
    theme: &Theme,
    severity: Severity,
    title: &str,
    message: &str,
    clickable: bool,
) -> Response {
    let (icon, colour) = match severity {
        Severity::Error => (icons::CLOSE, theme.error),
        Severity::Warning => (icons::WARNING, theme.warning),
    };
    let width = ui.available_width();
    let wrap = (width - ICON_WIDTH - 3.0 * PAD).max(40.0);
    let font = FontId::proportional(type_size::BODY);
    let painter = ui.painter().clone();
    let name = (!title.is_empty())
        .then(|| painter.layout(title.to_owned(), font.clone(), theme.text, wrap));
    let said = painter.layout(message.to_owned(), font, colour, wrap);
    let gap = if name.is_some() { 2.0 } else { 0.0 };
    let text_h = name.as_ref().map_or(0.0, |g| g.size().y) + gap + said.size().y;
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, text_h + 2.0 * PAD), sense);
    if !ui.is_rect_visible(rect) {
        return response;
    }
    if clickable && response.hovered() {
        painter.rect_filled(rect, 4.0, theme.raised);
    }
    // The icon sits on the middle of the text, whatever its height.
    painter.text(
        Pos2::new(rect.left() + PAD + ICON_WIDTH / 2.0, rect.center().y),
        Align2::CENTER_CENTER,
        icon,
        FontId::proportional(type_size::BODY + 2.0),
        colour,
    );
    let x = rect.left() + 2.0 * PAD + ICON_WIDTH;
    let mut y = rect.center().y - text_h / 2.0;
    if let Some(name) = name {
        let h = name.size().y;
        painter.galley(Pos2::new(x, y), name, theme.text);
        y += h + gap;
    }
    painter.galley(Pos2::new(x, y), said, colour);
    if clickable {
        return response.on_hover_cursor(CursorIcon::PointingHand);
    }
    response
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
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
        let summary = format!(
            "{}, {}",
            plural(errors, "error"),
            plural(findings.len() - errors, "warning")
        );
        ui.label(egui::RichText::new(summary).color(theme.text_weak));
        ui.add_space(4.0);
        let sheet = state.active_sheet();
        for (i, f) in findings.iter().enumerate().take(500) {
            // The block is named by its label, else what it holds, else what it is.
            let name = if !f.label.is_empty() {
                f.label.clone()
            } else if let Some(source) = f.source.as_deref().filter(|s| !s.trim().is_empty()) {
                source.to_owned()
            } else {
                sheet
                    .and_then(|s| s.doc.region(f.region))
                    .map(|r| r.summary())
                    .unwrap_or_default()
            };
            let row = row(ui, theme, f.severity, &name, &f.message, true);
            if row.hovered() {
                over = Some(f.region);
            }
            if row.clicked() {
                out.push(CommandId::GoToFinding(i as u16));
            }
        }
    }
    point_at(ui.ctx(), over);
}

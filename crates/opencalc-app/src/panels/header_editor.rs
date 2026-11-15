//! The header and footer editor of the worksheet in the
//! Properties panel: left, centre and right text for the header and the footer, and
//! optionally a different first page.

use eframe::egui::{self, RichText};
use opencalc_core::document::{HeaderFooter, PageText, MAX_HEADER_CHARS};
use opencalc_core::edit::Edit;

use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::theme::{type_size, Theme};
use crate::widgets;

/// A panel at least this wide puts a band's three boxes in a row.
const WIDE: f32 = 380.0;

/// One band's three boxes (left, centre, right). `pick` finds the band in the
/// whole setup, so a change rebuilds the setup with only that band replaced.
fn band(
    ui: &mut egui::Ui,
    theme: &Theme,
    salt: &str,
    all: &HeaderFooter,
    pick: fn(&mut HeaderFooter) -> &mut PageText,
    commit: &dyn Fn(HeaderFooter) -> Edit,
    edits: &mut Vec<CanvasCmd>,
) {
    let mut current = all.clone();
    let text = pick(&mut current).clone();
    // Three boxes side by side when the panel is wide enough, one under another when not.
    let wide = ui.available_width() >= WIDE;
    let mut boxes = |ui: &mut egui::Ui| {
        for (n, (hint, value)) in [
            ("left", &text.left),
            ("centre", &text.centre),
            ("right", &text.right),
        ]
        .into_iter()
        .enumerate()
        {
            let mut buffer = value.clone();
            let width = if wide {
                ((ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0).max(60.0)
            } else {
                ui.available_width()
            };
            let response = widgets::edit(
                ui,
                theme,
                egui::TextEdit::singleline(&mut buffer)
                    .id_salt((salt, n))
                    .hint_text(hint)
                    .desired_width(width)
                    .char_limit(MAX_HEADER_CHARS),
            );
            if response.changed() {
                let mut next = all.clone();
                let piece = pick(&mut next);
                match n {
                    0 => piece.left = buffer,
                    1 => piece.centre = buffer,
                    _ => piece.right = buffer,
                }
                edits.push(CanvasCmd::Edit(commit(next)));
            }
            if response.lost_focus() {
                edits.push(CanvasCmd::Seal);
            }
        }
    };
    if wide {
        ui.horizontal(boxes);
    } else {
        boxes(ui);
    }
}

/// The header and footer editor. `commit` turns the changed setup into the edit that
/// stores it (the worksheet's own, or one section's); `salt` keeps widget ids apart.
pub(super) fn headers(
    ui: &mut egui::Ui,
    state: &AppState,
    salt: &str,
    all: &HeaderFooter,
    commit: &dyn Fn(HeaderFooter) -> Edit,
    edits: &mut Vec<CanvasCmd>,
) {
    let heading = |ui: &mut egui::Ui, text: &str| {
        ui.label(
            RichText::new(text)
                .size(type_size::SMALL)
                .color(state.theme.text_weak),
        );
    };
    ui.add_space(6.0);
    heading(ui, "HEADER AND FOOTER");
    ui.label(
        RichText::new("Fields: {page} {pages} {title}")
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
    heading(
        ui,
        if all.different_first {
            "Header, later pages"
        } else {
            "Header"
        },
    );
    band(
        ui,
        &state.theme,
        &format!("{salt}-header"),
        all,
        |h| &mut h.header,
        commit,
        edits,
    );
    heading(
        ui,
        if all.different_first {
            "Footer, later pages"
        } else {
            "Footer"
        },
    );
    band(
        ui,
        &state.theme,
        &format!("{salt}-footer"),
        all,
        |h| &mut h.footer,
        commit,
        edits,
    );
    let mut first = all.different_first;
    if widgets::checkbox(ui, &state.theme, &mut first, "Different first page").changed() {
        let mut next = all.clone();
        next.different_first = first;
        edits.push(CanvasCmd::Edit(commit(next)));
        edits.push(CanvasCmd::Seal);
    }
    if all.different_first {
        heading(ui, "Header, first page");
        band(
            ui,
            &state.theme,
            &format!("{salt}-first-header"),
            all,
            |h| &mut h.first_header,
            commit,
            edits,
        );
        heading(ui, "Footer, first page");
        band(
            ui,
            &state.theme,
            &format!("{salt}-first-footer"),
            all,
            |h| &mut h.first_footer,
            commit,
            edits,
        );
    }
}

//! The Picture tab's Description group: words for anyone who cannot see the image, and what
//! the image is.

use eframe::egui::{self, Margin, Ui};
use opencalc_core::document::{PictureSpec, RegionId, RegionKind, MAX_PICTURE_TEXT};
use opencalc_core::edit::Edit;

use super::{kit, single};
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::theme::{type_size, Theme};
use crate::widgets;

/// The single selected picture region, if that is what is selected.
pub fn selected_picture(state: &AppState) -> Option<(RegionId, &PictureSpec)> {
    single(state, |k| match k {
        RegionKind::Picture(spec) => Some(&**spec),
        _ => None,
    })
}

/// The one selected picture has no image yet (so there is nothing to remove).
pub fn selected_is_empty(state: &AppState) -> bool {
    selected_picture(state).is_some_and(|(_, p)| p.is_empty())
}

pub fn alt(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some((id, spec)) = selected_picture(state) else {
        return;
    };
    let mut text = spec.alt.clone();
    let width = ui.available_width() - 2.0;
    let field = egui::TextEdit::multiline(&mut text)
        .id_salt(("picture-alt", id.0))
        .hint_text("What the picture shows, for anyone who cannot see it")
        .font(egui::FontId::proportional(type_size::RIBBON_LABEL + 0.5))
        .margin(Margin::symmetric(6, 3))
        .desired_width(width)
        .desired_rows(2)
        .char_limit(MAX_PICTURE_TEXT);
    // Two rows high, in a child of its own, so a long description scrolls inside the box
    // instead of making the ribbon taller.
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(width, 2.0 * kit::ROW_H), egui::Sense::hover());
    let mut child =
        ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(0.0, 1.0))));
    // Nothing of the box may spill onto the note row under it.
    child.set_clip_rect(rect.intersect(child.clip_rect()));
    let r = widgets::well(&mut child, theme, |ui| {
        egui::ScrollArea::vertical()
            .max_height(rect.height() - 2.0)
            .show(ui, |ui| ui.add_sized([width, rect.height() - 2.0], field))
            .inner
    });
    if r.changed() {
        out.push(CanvasCmd::Edit(Edit::SetPicture {
            id,
            spec: Box::new(spec.clone().with_alt(&text)),
        }));
    }
    if r.lost_focus() {
        out.push(CanvasCmd::Seal);
    }
    let about = match spec.dimensions() {
        Some((w, h)) if !spec.is_empty() => {
            let name = if spec.name.is_empty() {
                "image"
            } else {
                &spec.name
            };
            format!("{name}: {w} by {h} pixels")
        }
        _ => "No image yet (PNG, up to 2 MB)".to_owned(),
    };
    kit::note(ui, theme, &about);
}

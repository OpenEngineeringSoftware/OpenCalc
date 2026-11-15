//! What Draft view paints over the page besides the blocks: its notes and reference marks,
//! and the wash on Find matches.

use eframe::egui::{self, Pos2, Rect, Stroke, StrokeKind, Ui};
use opencalc_core::document::Region;

use super::adapt::{rect_of, Sizes};
use super::{page_marks, references, CanvasUi, CanvasView, Env};

/// Draft view's marks on the page: page numbers, outlines with their tooltips, and the
/// reference marks for the selection. Returns the reference chips for the pointer.
/// A block the Check window is pointing at: a heavy outline, so the row and the block
/// can be matched by eye.
fn highlight(
    painter: &egui::Painter,
    env: &Env,
    regions: &[Region],
    at: (&CanvasView, Pos2),
    sizes: &Sizes,
) {
    let Some(r) = env
        .highlight
        .and_then(|id| regions.iter().find(|r| r.id == id))
    else {
        return;
    };
    let screen = at.0.rect_to_screen(rect_of(r, sizes), at.1).expand(5.0);
    let stroke = Stroke::new(3.0_f32, env.theme.selection);
    painter.rect_stroke(screen, 4.0, stroke, StrokeKind::Outside);
}

pub(super) fn draft_marks(
    ui: &Ui,
    painter: &egui::Painter,
    env: &Env,
    regions: &[Region],
    (view, origin, rect): (&CanvasView, Pos2, Rect),
    (st, pages): (&CanvasUi, usize),
) -> Vec<references::Chip> {
    let roles = references::roles(env, &st.selection);
    let at = (view, origin);
    page_marks::paint(painter, env, (regions, &st.sizes), at, pages);
    highlight(painter, env, regions, at, &st.sizes);
    references::show(
        ui,
        painter,
        env,
        regions,
        (view, origin, rect),
        (st, &roles),
        pages,
    )
}

/// Regions with a Find match: a light wash, stronger on the current one.
pub(super) fn find_wash(
    painter: &egui::Painter,
    env: &Env,
    regions: &[Region],
    (view, origin): (&CanvasView, Pos2),
    sizes: &Sizes,
) {
    for r in regions.iter().filter(|r| env.found.regions.contains(&r.id)) {
        let screen = view.rect_to_screen(rect_of(r, sizes), origin).expand(2.0);
        let strong = env.found.current == Some(r.id);
        let alpha = if strong { 90 } else { 45 };
        let wash = eframe::egui::Color32::from_rgba_unmultiplied(255, 200, 0, alpha);
        painter.rect_filled(screen, 2.0, wash);
        if strong {
            let edge = Stroke::new(1.5_f32, eframe::egui::Color32::from_rgb(230, 160, 0));
            painter.rect_stroke(screen, 2.0, edge, StrokeKind::Outside);
        }
    }
}

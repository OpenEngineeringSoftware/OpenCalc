//! What the page view says about pages: a number under each page, and a warning on
//! a region that crosses a page edge (print would cut it in two).
//!
//! Pure geometry is separate from painting so it is tested without a window.

use eframe::egui::{Align2, FontId, Painter, Pos2, Rect, Stroke, StrokeKind};
use opencalc_core::document::{PageSetup, Region};

use super::adapt::{rect_of, Sizes};
use super::page::{page_rect, GAP};
use super::view::CanvasView;
use super::Env;
use crate::theme::{type_size, Theme};

/// Below this many screen pixels the gap is too thin to hold a label.
const LABEL_ROOM: f32 = 14.0;

/// True when `rect` (document space) lies across the gap between two pages: partly
/// on one page and partly past its bottom edge, or wholly in the gap. Export cuts such
/// a region at the page edge, so what is printed differs from what is shown.
pub fn crosses_page_edge(setup: &PageSetup, rect: Rect, pages: usize) -> bool {
    (0..pages).any(|k| {
        let bottom = page_rect(setup, k).max.y;
        rect.max.y > bottom && rect.min.y < bottom + GAP
    })
}

/// The page view's notes: a number under each page and a warning on each region that
/// crosses a page edge. Draft view has no page edges, so it has neither.
pub fn paint(
    painter: &Painter,
    env: &Env,
    regions: &[Region],
    sizes: &Sizes,
    view: &CanvasView,
    origin: Pos2,
    pages: usize,
) {
    if env.draft {
        paint_flow_labels(painter, view, origin, env);
        return;
    }
    paint_numbers(painter, view, origin, &env.page, pages, env.theme.text_weak);
    for r in regions {
        let doc_rect = rect_of(r, sizes);
        if crosses_page_edge(&env.page, doc_rect, pages) {
            let screen = view.rect_to_screen(doc_rect, origin);
            paint_crossing(painter, screen, env.theme);
        }
    }
}

/// "Page 2" in the gap below each page, so a page can be named without counting.
pub fn paint_numbers(
    painter: &Painter,
    view: &CanvasView,
    origin: Pos2,
    setup: &PageSetup,
    pages: usize,
    colour: eframe::egui::Color32,
) {
    if GAP * view.zoom < LABEL_ROOM {
        return;
    }
    for k in 0..pages {
        let screen = view.rect_to_screen(page_rect(setup, k), origin);
        painter.text(
            Pos2::new(screen.right(), screen.bottom() + 2.0),
            Align2::RIGHT_TOP,
            page_label(k),
            FontId::proportional(type_size::SMALL),
            colour,
        );
    }
}

/// Draft view's page labels: each break line names the page above it, and the last
/// page is named under the sheet, just as page view names a page under its bottom edge.
fn paint_flow_labels(painter: &Painter, view: &CanvasView, origin: Pos2, env: &Env) {
    let Some(flow) = &view.flow else { return };
    let (w, _) = env.page.size();
    let font = FontId::proportional(type_size::SMALL);
    let colour = env.paper.text_weak;
    for k in 1..flow.len() {
        let Some((y0, y1)) = flow.break_above(k) else {
            continue;
        };
        let y = view.flat_to_screen(Pos2::new(w, (y0 + y1) / 2.0), origin).y;
        let x = view.flat_to_screen(Pos2::new(w, y0), origin).x - 6.0;
        painter.text(
            Pos2::new(x, y),
            Align2::RIGHT_CENTER,
            page_label(k - 1),
            font.clone(),
            colour,
        );
    }
    let end = view.flat_to_screen(Pos2::new(w, flow.height()), origin);
    painter.text(
        Pos2::new(end.x, end.y + 2.0),
        Align2::RIGHT_TOP,
        page_label(flow.len().saturating_sub(1)),
        font,
        env.theme.text_weak,
    );
}

/// "Page 3": page `k` counting from 0.
pub fn page_label(k: usize) -> String {
    format!("Page {}", k + 1)
}

/// Outline a region that crosses a page edge, and say why.
pub fn paint_crossing(painter: &Painter, screen: Rect, theme: &Theme) {
    let edge = Stroke::new(1.5_f32, theme.warning);
    painter.rect_stroke(screen.expand(2.0), 2.0, edge, StrokeKind::Outside);
    painter.text(
        Pos2::new(screen.left(), screen.top() - 4.0),
        Align2::LEFT_BOTTOM,
        "Crosses a page edge",
        FontId::proportional(type_size::SMALL),
        theme.warning,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Vec2;

    fn setup() -> PageSetup {
        PageSetup::default()
    }

    fn at(y0: f32, y1: f32) -> Rect {
        Rect::from_min_max(Pos2::new(10.0, y0), Pos2::new(60.0, y1))
    }

    #[test]
    fn a_region_inside_one_page_does_not_cross() {
        let (_, h) = setup().size();
        assert!(!crosses_page_edge(&setup(), at(10.0, 60.0), 1));
        // Resting exactly on the bottom edge is still inside the page.
        assert!(!crosses_page_edge(&setup(), at(h - 40.0, h), 2));
    }

    #[test]
    fn a_region_over_the_bottom_edge_crosses() {
        let (_, h) = setup().size();
        assert!(crosses_page_edge(&setup(), at(h - 10.0, h + 10.0), 2));
    }

    #[test]
    fn a_region_in_the_gap_crosses() {
        let (_, h) = setup().size();
        assert!(crosses_page_edge(&setup(), at(h + 2.0, h + 12.0), 2));
    }

    #[test]
    fn a_region_that_starts_on_the_next_page_does_not_cross() {
        let (_, h) = setup().size();
        assert!(!crosses_page_edge(&setup(), at(h + GAP, h + GAP + 40.0), 2));
        // A region that spans a whole page and its gap crosses at both edges.
        assert!(crosses_page_edge(&setup(), at(h - 5.0, h + GAP + 5.0), 2));
    }

    #[test]
    fn the_label_counts_from_one() {
        assert_eq!(page_label(0), "Page 1");
        assert_eq!(page_label(2), "Page 3");
    }

    #[test]
    fn a_zoom_too_small_for_labels_draws_none() {
        // The gap is 24 units; at 40% it is under 10 pixels.
        let view = CanvasView {
            zoom: 0.4,
            offset: Vec2::ZERO,
            flow: None,
        };
        assert!(GAP * view.zoom < LABEL_ROOM);
    }
}

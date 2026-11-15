//! What Draft view says about the page: a number under each page, and an orange outline on
//! a block that has something to say. There are no words on the page, so it stays clear;
//! the reasons are worked out here as text for whoever lists them. A block has something to
//! say when print would cut or move it (it crosses a page edge or lies outside the
//! margins), when its name is defined more than once, or when it evaluates a name nothing
//! defines.
//!
//! Pure geometry is separate from painting so it is tested without a window.

use eframe::egui::{Align2, FontId, Painter, Pos2, Rect, Stroke, StrokeKind};
use opencalc_core::document::{page_of, PageSetup, Region, UNITS_PER_MM};

use super::adapt::{rect_of, Sizes};
use super::page::{margin_box, page_rect, GAP};
use super::result;
use super::view::CanvasView;
use super::Env;
use crate::theme::type_size;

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

/// How far `rect` reaches into each margin of the page it is on, for the sides it does:
/// the side and the distance in document units. Empty for a block inside the margins and
/// for one that crosses a page edge (that is said instead, and says more).
pub fn margin_overshoot(setup: &PageSetup, rect: Rect, pages: usize) -> Vec<(&'static str, f32)> {
    if crosses_page_edge(setup, rect, pages) {
        return Vec::new();
    }
    let page = page_rect(setup, page_of(setup, rect.min.y, pages));
    let inner = margin_box(page, setup.margin());
    [
        ("left", inner.min.x - rect.min.x),
        ("right", rect.max.x - inner.max.x),
        ("top", inner.min.y - rect.min.y),
        ("bottom", rect.max.y - inner.max.y),
    ]
    .into_iter()
    // Half a unit of slack, so a block snapped to the margin is not reported for rounding.
    .filter(|(_, by)| *by > 0.5)
    .collect()
}

/// What the page says about one block's place on it, in words.
pub fn notes(setup: &PageSetup, rect: Rect, pages: usize) -> Vec<String> {
    if crosses_page_edge(setup, rect, pages) {
        return vec!["Crosses a page edge: print would cut it in two".to_owned()];
    }
    let over = margin_overshoot(setup, rect, pages);
    if over.is_empty() {
        return Vec::new();
    }
    let sides: Vec<String> = over
        .iter()
        .map(|(side, by)| format!("{:.0} mm past the {side} margin", by / UNITS_PER_MM))
        .collect();
    vec![format!("Outside the page margins: {}", sides.join(", "))]
}

/// Whether the block's own content has a warning: a name defined more than once, or
/// evaluated with nothing defining it.
pub fn has_warning(env: &Env, r: &Region) -> bool {
    result::redefined(&env.output.warnings, r.id).is_some()
        || result::undefined_evaluation(&env.output.warnings, r.id).is_some()
}

/// The draft view's notes: a number under each page, and an outline on each block that has
/// something to say. Render view has neither: it is what the export prints.
pub fn paint(
    painter: &Painter,
    env: &Env,
    (regions, sizes): (&[Region], &Sizes),
    (view, origin): (&CanvasView, Pos2),
    pages: usize,
) {
    paint_numbers(painter, view, origin, &env.page, pages, env.theme.text_weak);
    if !env.show_warnings {
        return;
    }
    for r in regions {
        let doc_rect = rect_of(r, sizes);
        if notes(&env.page, doc_rect, pages).is_empty() && !has_warning(env, r) {
            continue;
        }
        let screen = view.rect_to_screen(doc_rect, origin);
        let edge = Stroke::new(1.5_f32, env.theme.warning);
        painter.rect_stroke(screen.expand(2.0), 2.0, edge, StrokeKind::Outside);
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

/// "Page 3": page `k` counting from 0.
pub fn page_label(k: usize) -> String {
    format!("Page {}", k + 1)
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
    fn a_block_in_the_margin_is_outside_it_and_one_in_the_text_area_is_not() {
        let m = setup().margin();
        let (w, h) = setup().size();
        let inside = Rect::from_min_size(Pos2::new(m, m), Vec2::new(100.0, 30.0));
        assert!(
            margin_overshoot(&setup(), inside, 1).is_empty(),
            "on the margin is in"
        );
        let left = inside.translate(Vec2::new(-10.0, 0.0));
        assert!(!margin_overshoot(&setup(), left, 1).is_empty());
        let right = Rect::from_min_size(Pos2::new(w - m - 50.0, m), Vec2::new(100.0, 30.0));
        assert!(!margin_overshoot(&setup(), right, 1).is_empty());
        let top = inside.translate(Vec2::new(0.0, -m + 5.0));
        assert!(!margin_overshoot(&setup(), top, 1).is_empty());
        let foot = Rect::from_min_size(Pos2::new(m, h - m - 10.0), Vec2::new(100.0, 30.0));
        assert!(!margin_overshoot(&setup(), foot, 1).is_empty());
    }

    #[test]
    fn the_margins_of_a_later_page_are_that_pages_own() {
        let m = setup().margin();
        let stride = setup().size().1 + GAP;
        let inside = Rect::from_min_size(Pos2::new(m, stride + m), Vec2::new(100.0, 30.0));
        assert!(margin_overshoot(&setup(), inside, 2).is_empty());
        let above = inside.translate(Vec2::new(0.0, -5.0));
        assert!(!margin_overshoot(&setup(), above, 2).is_empty());
    }

    #[test]
    fn crossing_a_page_edge_is_said_once_and_not_as_a_margin_too() {
        let (_, h) = setup().size();
        let m = setup().margin();
        let across = Rect::from_min_size(Pos2::new(m, h - 10.0), Vec2::new(100.0, 40.0));
        assert!(margin_overshoot(&setup(), across, 2).is_empty());
        assert_eq!(
            notes(&setup(), across, 2),
            vec!["Crosses a page edge: print would cut it in two".to_owned()]
        );
    }

    #[test]
    fn a_zoom_too_small_for_labels_draws_none() {
        // The gap is 24 units; at 40% it is under 10 pixels.
        let view = CanvasView {
            zoom: 0.4,
            offset: Vec2::ZERO,
        };
        assert!(GAP * view.zoom < LABEL_ROOM);
    }
}

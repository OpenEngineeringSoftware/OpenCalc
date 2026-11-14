//! Page geometry and painting: white pages stacked on the desk.
//!
//! Pages are a background and a measure. Regions keep their document coordinates;
//! the page setup only decides where page edges fall. Page `k` (from 0) has its top
//! at `k * (height + GAP)`, so there is a gap between pages that regions may cross.
//! Pure geometry is separate from painting so it is tested without a window.

use eframe::egui::{
    epaint::Shadow, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2,
};
use opencalc_core::document::{page_text, Background, PageSetup, Region, Section, PATTERN_SPACING};

use super::adapt::{rect_of, Sizes};
use super::view::{CanvasView, MAX_ZOOM, MIN_ZOOM};
use super::Env;

/// Space between two pages, in document units.
pub const GAP: f32 = 24.0;
/// Screen pixels kept free around a fitted page.
const FIT_MARGIN: f32 = 24.0;

/// The rectangle of page `k` in document space.
pub fn page_rect(setup: &PageSetup, k: usize) -> Rect {
    let (w, h) = setup.size();
    let top = k as f32 * (h + GAP);
    Rect::from_min_size(Pos2::new(0.0, top), Vec2::new(w, h))
}

/// How many pages are needed for content reaching down to `bottom` (document y).
/// Always at least one. Content that ends in the gap below page `k` spills onto the
/// next page, so that page exists.
pub fn page_count(setup: &PageSetup, bottom: f32) -> usize {
    let (_, h) = setup.size();
    if !(bottom.is_finite() && bottom > h) {
        return 1;
    }
    let stride = h + GAP;
    let k = (bottom / stride).floor();
    let into = bottom - k * stride;
    // Pages are at most a few hundred long; clamp rather than trust the input.
    let k = k.min(10_000.0) as usize;
    if into <= h {
        k + 1
    } else {
        k + 2
    }
}

/// Pages for content reaching down to `bottom` and for the section breaks: a break
/// starts its page, so the page exists even when nothing is on it yet.
pub fn pages_needed(setup: &PageSetup, bottom: f32, sections: &[Section]) -> usize {
    let by_breaks = sections.last().map_or(0, |s| s.start_page.min(10_000) + 1);
    page_count(setup, bottom).max(by_breaks)
}

/// Which page (from 0) a document y falls on or is nearest to, given `count` pages.
pub fn page_at(setup: &PageSetup, y: f32, count: usize) -> usize {
    let (_, h) = setup.size();
    let stride = h + GAP;
    if !y.is_finite() || y <= 0.0 {
        return 0;
    }
    // A y in the gap below a page belongs to that page until the halfway point.
    ((y + GAP / 2.0) / stride).floor().min((count - 1) as f32) as usize
}

/// The lowest edge of any region, or 0 when there are none.
pub fn content_bottom(regions: &[Region], sizes: &Sizes) -> f32 {
    regions
        .iter()
        .map(|r| rect_of(r, sizes).max.y)
        .fold(0.0_f32, f32::max)
}

/// A view that shows the page's full width, centred, at no more than 100%.
pub fn fit_width(setup: &PageSetup, viewport: Vec2) -> CanvasView {
    let (w, _) = setup.size();
    let zoom = ((viewport.x - 2.0 * FIT_MARGIN) / w).clamp(MIN_ZOOM, MAX_ZOOM.min(1.0));
    CanvasView {
        zoom,
        offset: Vec2::new((viewport.x - w * zoom) / 2.0, FIT_MARGIN),
        flow: None,
    }
}

/// The colour of the pattern lines and dots.
const PATTERN: Color32 = Color32::from_rgb(208, 213, 224);

/// The colour of the paper for `setup`, and the plain white that goes with `print`
/// being false (exports leave the tint out unless the setup asks for it).
pub fn paper_colour(setup: &PageSetup, printing: bool) -> Color32 {
    if printing && !setup.print_background {
        return Color32::WHITE;
    }
    let [r, g, b] = setup.tint.rgb();
    Color32::from_rgb(r, g, b)
}

/// Fill `rect` (a page, or the whole sheet in draft view) with the paper colour and
/// the background pattern, drawn at `zoom`. With `printing`, a setup that does not
/// ask for the background in exports gets plain white.
pub fn paint_paper(painter: &Painter, rect: Rect, zoom: f32, setup: &PageSetup, printing: bool) {
    painter.rect_filled(rect, 0.0, paper_colour(setup, printing));
    if (printing && !setup.print_background) || setup.background == Background::Plain {
        return;
    }
    let step = PATTERN_SPACING * zoom;
    if step < 5.0 {
        return;
    }
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    let stroke = Stroke::new(1.0_f32, PATTERN);
    let columns = (rect.width() / step).floor() as i32;
    let rows = (rect.height() / step).floor() as i32;
    match setup.background {
        Background::Plain => {}
        Background::Grid | Background::Lines => {
            for j in 1..=rows {
                painter.hline(rect.x_range(), rect.top() + j as f32 * step, stroke);
            }
            if setup.background == Background::Grid {
                for i in 1..=columns {
                    painter.vline(rect.left() + i as f32 * step, rect.y_range(), stroke);
                }
            }
        }
        Background::Dots => {
            for j in 1..=rows {
                for i in 1..=columns {
                    let at = Pos2::new(rect.left() + i as f32 * step, rect.top() + j as f32 * step);
                    painter.circle_filled(at, (1.2 * zoom).max(0.8), PATTERN);
                }
            }
        }
    }
}

/// Margins narrower than this (document units) have no room for header text.
const MIN_BAND: f32 = 28.0;
/// Header and footer text size, in document units.
const BAND_TEXT: f32 = 10.0;

/// Print the header and footer of page `k` (of `pages`) in the margins of `page`,
/// which is the page's rectangle on the screen drawn at `zoom`.
pub fn header_footer(
    painter: &Painter,
    page: Rect,
    zoom: f32,
    setup: &PageSetup,
    env: &Env,
    k: usize,
    pages: usize,
) {
    let margin = setup.margin();
    if margin < MIN_BAND {
        return;
    }
    let (header, footer, section) = page_text(env.headers, env.sections, k);
    let m = margin * zoom;
    let third = (page.width() - 2.0 * m) / 3.0;
    let font = FontId::proportional(BAND_TEXT * zoom);
    for (band, y) in [
        (header, page.top() + m * 0.5),
        (footer, page.bottom() - m * 0.5),
    ] {
        if band.is_blank() {
            continue;
        }
        let pieces = band.expanded(k + 1, pages, env.title, section);
        for (n, text) in pieces.iter().enumerate() {
            if text.is_empty() {
                continue;
            }
            let x0 = page.left() + m + third * n as f32;
            let cell = Rect::from_min_max(
                Pos2::new(x0, y - m * 0.5),
                Pos2::new(x0 + third, y + m * 0.5),
            );
            let (anchor, x) = match n {
                0 => (Align2::LEFT_CENTER, cell.left()),
                1 => (Align2::CENTER_CENTER, cell.center().x),
                _ => (Align2::RIGHT_CENTER, cell.right()),
            };
            painter.with_clip_rect(cell).text(
                Pos2::new(x, y),
                anchor,
                text,
                font.clone(),
                env.paper.text_weak,
            );
        }
    }
}

/// The text area of a page: the page inset by the margin on every side.
pub fn margin_box(page: Rect, margin: f32) -> Rect {
    page.shrink(margin.min(page.width().min(page.height()) / 2.0))
}

/// Document y of the top of page `k`'s text area: its top margin.
pub fn text_top(setup: &PageSetup, k: usize) -> f32 {
    k as f32 * (setup.size().1 + GAP) + setup.margin()
}

/// The height of a page's text area, inside the top and bottom margins.
pub fn text_height(setup: &PageSetup) -> f32 {
    (setup.size().1 - 2.0 * setup.margin()).max(0.0)
}

/// The least of a page's text area above a break's line: one line of text, so the line
/// can never be dragged to where it and the page above it have no height to show.
pub const MIN_AT: f32 = 24.0;

/// Document y of a section break's line. It is on the page above the one the section
/// starts, at the break's own place there (`Section::at`), or at the foot of that page's
/// text area when it has none.
pub fn break_y(setup: &PageSetup, section: &Section) -> f32 {
    let above = section.start_page.saturating_sub(1);
    let height = text_height(setup);
    text_top(setup, above)
        + section
            .at
            .unwrap_or(height)
            .clamp(MIN_AT.min(height), height)
}

/// The strip above page `k` on the screen: the gap between pages in page view, the
/// break line in draft view. Section markers sit in it.
pub fn break_strip(view: &CanvasView, setup: &PageSetup, origin: Pos2, k: usize) -> Rect {
    let (w, _) = setup.size();
    let (y0, y1) = match view.flow.as_ref().and_then(|f| f.break_above(k)) {
        Some(range) => range,
        None => {
            let top = page_rect(setup, k).min.y;
            (top - GAP, top)
        }
    };
    Rect::from_min_max(
        view.flat_to_screen(Pos2::new(0.0, y0), origin),
        view.flat_to_screen(Pos2::new(w, y1), origin),
    )
}

/// One page's text area on the screen, and where its grid lattice starts.
pub struct Drawn {
    /// Inside the margins: what the grid is clipped to. In draft view, the width of
    /// the margin box and the height of the page's slice.
    pub area: Rect,
    pub anchor: Pos2,
}

/// Draft view: one continuous sheet, each page cut down to where it has content, a
/// shaded break line between pages, and the margins drawn down both sides.
fn paint_draft(
    painter: &Painter,
    viewport: Rect,
    view: &CanvasView,
    origin: Pos2,
    setup: &PageSetup,
    env: &Env,
) -> Vec<Drawn> {
    let Some(flow) = &view.flow else {
        return Vec::new();
    };
    let (w, _) = setup.size();
    let margin = setup.margin();
    let at = |x: f32, flat: f32| view.flat_to_screen(Pos2::new(x, flat), origin);
    let sheet = Rect::from_min_max(at(0.0, 0.0), at(w, flow.height()));
    if !sheet.intersects(viewport) {
        return Vec::new();
    }
    let shadow = Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 0,
        color: Color32::from_black_alpha(90),
    };
    painter.add(shadow.as_shape(sheet, 0.0));
    paint_paper(painter, sheet, view.zoom, setup, false);
    let line = Stroke::new(1.0_f32, env.paper.border);
    let shade = env.paper.border.gamma_multiply(0.25);
    let dashed = |points: [Pos2; 2]| Shape::dashed_line(&points, line, 5.0, 4.0);
    let stride = setup.size().1 + GAP;
    let mut drawn = Vec::new();
    for k in 0..flow.len() {
        let Some(slice) = flow.slice(k) else { continue };
        let top = slice.flat;
        let bottom = slice.flat + (slice.end - slice.start);
        if k > 0 {
            if let Some((y0, y1)) = flow.break_above(k) {
                let strip = Rect::from_min_max(at(0.0, y0), at(w, y1));
                painter.rect_filled(strip, 0.0, shade);
                painter.hline(strip.x_range(), strip.top(), line);
                painter.hline(strip.x_range(), strip.bottom(), line);
            }
        }
        // The side margins, down every page's slice. They are what content is laid out
        // against. The top and bottom margins frame a whole sheet and hold its header
        // and footer, so they belong to page view; here a page is cut to its content
        // and the break lines show where one ends and the next begins.
        painter.extend(dashed([at(margin, top), at(margin, bottom)]));
        painter.extend(dashed([at(w - margin, top), at(w - margin, bottom)]));
        let page_top = k as f32 * stride;
        drawn.push(Drawn {
            area: Rect::from_min_max(at(margin, top), at(w - margin, bottom)),
            anchor: view.doc_to_screen(Pos2::new(margin, page_top + margin), origin),
        });
    }
    drawn
}

/// Draw the pages that are visible in `viewport`, and say where each page's text area
/// and grid are, for clipping what is painted on them.
pub fn paint(
    painter: &Painter,
    viewport: Rect,
    view: &CanvasView,
    origin: Pos2,
    setup: &PageSetup,
    count: usize,
    env: &Env,
) -> Vec<Drawn> {
    let paper = env.paper;
    if env.draft {
        return paint_draft(painter, viewport, view, origin, setup, env);
    }
    let mut drawn = Vec::new();
    for k in 0..count {
        let screen = view.rect_to_screen(page_rect(setup, k), origin);
        if !screen.intersects(viewport) {
            continue;
        }
        let shadow = Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: Color32::from_black_alpha(90),
        };
        painter.add(shadow.as_shape(screen, 0.0));
        paint_paper(painter, screen, view.zoom, setup, false);
        header_footer(painter, screen, view.zoom, setup, env, k, count);
        // The margin box, dashed, so the text area is plain to see.
        let inner = view.rect_to_screen(margin_box(page_rect(setup, k), setup.margin()), origin);
        let corners = [
            inner.left_top(),
            inner.right_top(),
            inner.right_bottom(),
            inner.left_bottom(),
            inner.left_top(),
        ];
        let stroke = Stroke::new(1.0_f32, paper.border);
        painter.extend(Shape::dashed_line(&corners, stroke, 5.0, 4.0));
        drawn.push(Drawn {
            area: inner,
            anchor: inner.min,
        });
    }
    drawn
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencalc_core::document::PaperSize;

    fn a4() -> PageSetup {
        PageSetup::default()
    }

    #[test]
    fn page_rectangles_stack_with_a_gap() {
        let (w, h) = a4().size();
        let (p0, p1) = (page_rect(&a4(), 0), page_rect(&a4(), 1));
        assert_eq!(p0.min, Pos2::ZERO);
        assert_eq!(p0.size(), Vec2::new(w, h));
        assert_eq!(p1.min.y, h + GAP);
        assert_eq!(p1.min.x, 0.0);
    }

    #[test]
    fn a_section_break_makes_its_page_even_when_it_is_empty() {
        let setup = a4();
        let breaks = [Section::new("Annex", 3)];
        assert_eq!(pages_needed(&setup, 0.0, &[]), 1);
        assert_eq!(pages_needed(&setup, 0.0, &breaks), 4);
        let (_, h) = setup.size();
        let tall = 5.0 * (h + GAP);
        assert!(
            pages_needed(&setup, tall, &breaks) >= 5,
            "content can need more"
        );
    }

    #[test]
    fn pages_are_added_only_when_content_needs_them() {
        let setup = a4();
        let (_, h) = setup.size();
        assert_eq!(page_count(&setup, 0.0), 1);
        assert_eq!(page_count(&setup, -50.0), 1);
        assert_eq!(
            page_count(&setup, h),
            1,
            "exactly the page height still fits"
        );
        assert_eq!(
            page_count(&setup, h + 1.0),
            2,
            "spills into the gap, so page 2 exists"
        );
        assert_eq!(page_count(&setup, h + GAP + 10.0), 2);
        assert_eq!(page_count(&setup, 2.0 * h + GAP), 2);
        assert_eq!(page_count(&setup, 2.0 * h + GAP + 5.0), 3);
        assert_eq!(page_count(&setup, f32::NAN), 1);
        assert_eq!(page_count(&setup, f32::INFINITY), 1);
        // An absurd extent is clamped, not allocated.
        assert!(page_count(&setup, 1e30) <= 10_002);
    }

    #[test]
    fn the_page_in_view_follows_the_y_position() {
        let setup = a4();
        let (_, h) = setup.size();
        assert_eq!(page_at(&setup, 0.0, 3), 0);
        assert_eq!(page_at(&setup, h * 0.5, 3), 0);
        assert_eq!(page_at(&setup, h + GAP + 100.0, 3), 1);
        assert_eq!(page_at(&setup, 1e9, 3), 2, "never past the last page");
        assert_eq!(page_at(&setup, -40.0, 3), 0);
        assert_eq!(page_at(&setup, f32::NAN, 3), 0);
    }

    #[test]
    fn landscape_and_letter_change_the_geometry() {
        let landscape = PageSetup {
            landscape: true,
            ..a4()
        };
        assert!(page_rect(&landscape, 0).width() > page_rect(&a4(), 0).width());
        let letter = PageSetup {
            paper: PaperSize::Letter,
            ..a4()
        };
        assert!(page_rect(&letter, 0).height() < page_rect(&a4(), 0).height());
    }

    #[test]
    fn fitting_shows_the_whole_width_centred_and_never_enlarges() {
        let setup = a4();
        let (w, _) = setup.size();
        let narrow = fit_width(&setup, Vec2::new(500.0, 700.0));
        assert!(narrow.zoom < 1.0);
        let left = narrow.offset.x;
        let right = 500.0 - (left + w * narrow.zoom);
        assert!((left - right).abs() < 0.01 && left >= 0.0, "{left} {right}");
        let wide = fit_width(&setup, Vec2::new(3000.0, 700.0));
        assert_eq!(wide.zoom, 1.0);
        assert!(wide.offset.x > 0.0);
        // A tiny viewport still gives a usable zoom.
        assert!(fit_width(&setup, Vec2::new(10.0, 10.0)).zoom >= MIN_ZOOM);
    }

    #[test]
    fn the_margin_box_is_the_page_inset_on_every_side() {
        let page = page_rect(&a4(), 0);
        let inner = margin_box(page, 75.0);
        assert_eq!(inner.min, page.min + Vec2::splat(75.0));
        assert_eq!(inner.max, page.max - Vec2::splat(75.0));
        // A margin too big for the page leaves a point, never an inverted box.
        let squeezed = margin_box(page, 1e6);
        assert!(squeezed.width() >= 0.0 && squeezed.height() >= 0.0);
    }
}

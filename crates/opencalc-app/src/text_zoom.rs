//! Text on the page laid out the same at every zoom.
//!
//! egui lays text out in screen pixels: a font's size is rounded to a whole pixel, and the pen
//! to a whole pixel after every letter. So a line's width does not grow in step with the zoom,
//! while the width it wraps in does, and a paragraph would break in different places, and run
//! past its box, as the page is zoomed; a formula, built from many pieces of text, would shift
//! its pieces by a pixel or two at each step. Here text is laid out once at a fixed size in
//! pixels (the same at every zoom, on every screen and in an export): the
//! [`reference_zoom`]. Each of its lines is then drawn at the zoom with its letters where that
//! layout puts them, scaled. Every character of the text is kept, so a cursor finds the same
//! places in it.

use std::sync::Arc;

use eframe::egui::epaint::text::{Fonts, Row};
use eframe::egui::text::{LayoutJob, LayoutSection};
use eframe::egui::{Galley, Pos2, Rect, Vec2};

/// Pixels per page unit of the layout every zoom is scaled from. Large enough that rounding to
/// whole pixels moves a letter by a small part of its width.
const REFERENCE_PIXELS: f32 = 2.0;

/// The zoom (points per page unit) that every zoom's text is scaled from on this screen: the
/// same size in pixels whatever the screen's scale.
pub fn reference_zoom(fonts: &Fonts) -> f32 {
    REFERENCE_PIXELS / fonts.pixels_per_point()
}

/// Lay out wrapped text at `zoom` in `wrap` points of width. `build` makes the job for a scale
/// (of the text's size at this zoom) and a width to wrap in.
pub fn wrapped(
    fonts: &Fonts,
    zoom: f32,
    wrap: f32,
    build: impl Fn(f32, f32) -> LayoutJob,
) -> Arc<Galley> {
    let scale = reference_zoom(fonts) / zoom;
    let reference = fonts.layout_job(build(scale, wrap * scale));
    rescaled(fonts, &reference, 1.0 / scale)
}

/// `reference` drawn `f` times as large, every letter where it has it, scaled. Its lines
/// break, and end in an ellipsis, where the reference's do.
pub fn rescaled(fonts: &Fonts, reference: &Galley, f: f32) -> Arc<Galley> {
    let mut job = (*reference.job).clone();
    job.wrap.max_width = f32::INFINITY;
    for s in &mut job.sections {
        s.leading_space *= f;
        let format = &mut s.format;
        format.font_id.size *= f;
        format.extra_letter_spacing *= f;
        format.line_height = format.line_height.map(|h| h * f);
        format.underline.width *= f;
        format.strikethrough.width *= f;
    }
    Arc::new(stack(fonts, job, reference, f))
}

/// The job for one line: the letters of `model` (a row of the reference, which may end in an
/// ellipsis that is not in the text) in the sections of `job` they come from, with the index in
/// `job` of each section it uses. An empty line keeps the section it starts in, for its height.
fn line_job(job: &LayoutJob, model: &Row) -> (LayoutJob, Vec<u32>) {
    let mut part = LayoutJob {
        halign: job.halign,
        ..LayoutJob::default()
    };
    part.wrap.max_width = f32::INFINITY;
    let mut map: Vec<u32> = Vec::new();
    let format = |i: u32| {
        job.sections
            .get(i as usize)
            .map(|s| s.format.clone())
            .unwrap_or_default()
    };
    for g in &model.glyphs {
        if map.last() != Some(&g.section_index) {
            let at = part.text.len();
            part.sections.push(LayoutSection {
                leading_space: 0.0,
                byte_range: at..at,
                format: format(g.section_index),
            });
            map.push(g.section_index);
        }
        part.text.push(g.chr);
        if let Some(s) = part.sections.last_mut() {
            s.byte_range.end = part.text.len();
        }
    }
    if map.is_empty() {
        let i = model.section_index_at_start;
        part.sections.push(LayoutSection {
            leading_space: 0.0,
            byte_range: 0..0,
            format: format(i),
        });
        map.push(i);
    }
    (part, map)
}

/// `job` laid out a line at a time, each line holding the letters of a row of `reference`
/// where that row has them, `f` times as far apart.
fn stack(fonts: &Fonts, job: LayoutJob, reference: &Galley, f: f32) -> Galley {
    let ppp = fonts.pixels_per_point();
    let px = |x: f32| (x * ppp).round() / ppp;
    let mut rows = Vec::with_capacity(reference.rows.len());
    for model in &reference.rows {
        let (part, map) = line_job(&job, model);
        let line = fonts.layout_job(part);
        let Some(row) = line.rows.first() else {
            continue;
        };
        let mut row = row.clone();
        let to_job = |i: u32| map.get(i as usize).copied().unwrap_or(0);
        row.section_index_at_start = to_job(row.section_index_at_start);
        row.glyphs
            .iter_mut()
            .for_each(|g| g.section_index = to_job(g.section_index));
        if row.glyphs.len() == model.glyphs.len() {
            place_letters(&mut row, model, f, px);
        }
        let top = px(model.rect.min.y * f);
        row.glyphs.iter_mut().for_each(|g| g.pos.y += top);
        row.visuals.mesh.translate(Vec2::new(0.0, top));
        row.rect = Rect::from_min_max(
            Pos2::new(model.rect.min.x * f, top),
            Pos2::new(model.rect.max.x * f, px(model.rect.max.y * f)),
        );
        row.visuals.mesh_bounds = row.visuals.mesh.calc_bounds();
        row.ends_with_newline = model.ends_with_newline;
        rows.push(row);
    }
    let rect = rows.iter().fold(Rect::ZERO, |r, row| r.union(row.rect));
    Galley {
        job: Arc::new(job),
        elided: reference.elided,
        rect,
        mesh_bounds: rows
            .iter()
            .fold(Rect::NOTHING, |r, row| r.union(row.visuals.mesh_bounds)),
        num_vertices: rows.iter().map(|r| r.visuals.mesh.vertices.len()).sum(),
        num_indices: rows.iter().map(|r| r.visuals.mesh.indices.len()).sum(),
        pixels_per_point: ppp,
        rows,
    }
}

/// Move each letter of `row` across to where `model` has it, `f` times as far. A letter moves
/// by whole pixels, so it stays as sharp as egui drew it; backgrounds and underlines stretch
/// with the letters under them.
fn place_letters(row: &mut Row, model: &Row, f: f32, px: impl Fn(f32) -> f32) {
    // How far each letter's left edge moves, and its right end, as (old x, shift).
    let mut knots: Vec<(f32, f32)> = Vec::with_capacity(row.glyphs.len() + 1);
    let end = match (row.glyphs.last(), model.glyphs.last()) {
        (Some(g), Some(m)) => Some((g.max_x(), m.max_x() * f - g.max_x())),
        _ => None,
    };
    for (g, m) in row.glyphs.iter_mut().zip(&model.glyphs) {
        let shift = px(m.pos.x * f - g.pos.x);
        knots.push((g.pos.x, shift));
        g.pos.x += shift;
        g.advance_width = m.advance_width * f;
    }
    knots.extend(end);
    let mesh = &mut row.visuals.mesh;
    let letters = row.visuals.glyph_vertex_range.clone();
    // The letters' own vertices, four to each letter that has a picture, in order.
    let mut quads = row
        .glyphs
        .iter()
        .zip(&knots)
        .filter(|(g, _)| !g.uv_rect.is_nothing())
        .map(|(_, k)| k.1);
    for chunk in mesh.vertices[letters.clone()].chunks_mut(4) {
        let shift = quads.next().unwrap_or(0.0);
        chunk.iter_mut().for_each(|v| v.pos.x += shift);
    }
    for (i, v) in mesh.vertices.iter_mut().enumerate() {
        if !letters.contains(&i) {
            v.pos.x += shift_at(&knots, v.pos.x);
        }
    }
}

/// The shift at `x`, between the knots on either side of it.
fn shift_at(knots: &[(f32, f32)], x: f32) -> f32 {
    match knots.iter().position(|k| k.0 >= x) {
        None => knots.last().map_or(0.0, |k| k.1),
        Some(0) => knots[0].1,
        Some(i) => {
            let ((x0, s0), (x1, s1)) = (knots[i - 1], knots[i]);
            let t = if x1 > x0 { (x - x0) / (x1 - x0) } else { 1.0 };
            s0 + (s1 - s0) * t
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Color32;
    use opencalc_core::document::{FontStyle, Run, RunStyle, TextAlign};

    const TEXT: &str = "The heat lost through the wall is found from the overall coefficient, \
        the area and the difference in temperature between the inside and the outside air. \
        Each layer of the wall adds its own resistance, and the film on either face adds a \
        little more.\n\nA second paragraph, after an empty line, wraps on its own.";

    const WIDTH: f32 = 300.0;

    fn job(style: FontStyle, scale: f32, zoom: f32, width: f32, runs: &[Run]) -> LayoutJob {
        let size = 13.0 * zoom * scale;
        let black = Color32::BLACK;
        crate::canvas::text_style::job_runs(TEXT, style, runs, size, zoom * scale, black, width)
    }

    fn lay(fonts: &Fonts, style: FontStyle, zoom: f32, runs: &[Run]) -> Arc<Galley> {
        wrapped(fonts, zoom, WIDTH * zoom, |s, w| {
            job(style, s, zoom, w, runs)
        })
    }

    /// The characters on each line.
    fn breaks(g: &Galley) -> Vec<(usize, bool)> {
        g.rows
            .iter()
            .map(|r| (r.glyphs.len(), r.ends_with_newline))
            .collect()
    }

    fn zooms() -> impl Iterator<Item = f32> {
        (0..60).map(|i| 0.5 + i as f32 * 0.0437)
    }

    fn fonts(ppp: f32) -> Fonts {
        Fonts::new(ppp, 8192, crate::fonts::definitions())
    }

    #[test]
    fn the_text_is_laid_out_the_same_at_every_zoom_and_screen() {
        let runs = [Run {
            len: 40,
            style: RunStyle {
                bold: true,
                size: Some(12),
                underline: true,
                ..RunStyle::default()
            },
        }];
        let first = lay(&fonts(1.0), FontStyle::default(), 1.0, &runs);
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            let fonts = fonts(ppp);
            for zoom in zooms() {
                let g = lay(&fonts, FontStyle::default(), zoom, &runs);
                let at = format!("zoom {zoom} at {ppp}");
                assert!(g.rows.len() > 4, "the text wraps");
                assert_eq!(breaks(&g), breaks(&first), "{at}");
                let chars: usize = breaks(&g).iter().map(|(n, nl)| n + usize::from(*nl)).sum();
                assert_eq!(chars, TEXT.chars().count(), "every character is kept");
                for pair in g.rows.windows(2) {
                    assert_eq!(pair[0].rect.max.y, pair[1].rect.min.y, "no gaps");
                }
                // Every letter is where it is at 100 %, scaled, to within the pixels both snap to.
                for (row, model) in g.rows.iter().zip(&first.rows) {
                    for (a, b) in row.glyphs.iter().zip(&model.glyphs) {
                        let off = (a.pos.x / zoom - b.pos.x).abs() * zoom * ppp;
                        assert!(
                            off <= 0.51 + 0.5 * zoom * ppp,
                            "{} is {off} px out, {at}",
                            a.chr
                        );
                    }
                }
                let height = (g.rect.height() / zoom - first.rect.height()).abs();
                assert!(
                    height * zoom * ppp <= 0.51 + 0.5 * zoom * ppp,
                    "the same height, {at}"
                );
            }
        }
    }

    #[test]
    fn egui_alone_does_break_differently_as_the_zoom_changes() {
        // What the module is for: without it, these zooms do not agree.
        let fonts = fonts(1.0);
        let style = FontStyle::default();
        let plain: Vec<_> = zooms()
            .map(|z| breaks(&fonts.layout_job(job(style, 1.0, z, WIDTH * z, &[]))))
            .collect();
        assert!(plain.windows(2).any(|p| p[0] != p[1]));
    }

    #[test]
    fn centred_lines_stay_centred() {
        let style = FontStyle {
            align: TextAlign::Centre,
            ..FontStyle::default()
        };
        let g = lay(&fonts(1.25), style, 1.37, &[]);
        for row in &g.rows {
            assert!(
                (row.rect.min.x + row.rect.max.x).abs() <= 2.0,
                "{:?}",
                row.rect
            );
        }
    }

    #[test]
    fn a_cursor_finds_the_same_place_as_in_the_text() {
        let g = lay(&fonts(1.0), FontStyle::default(), 1.37, &[]);
        let end = g.from_ccursor(eframe::egui::text::CCursor::new(TEXT.chars().count()));
        assert_eq!(end.rcursor.row, g.rows.len() - 1);
        assert_eq!(g.text(), TEXT);
        // The fifth letter of the second line is found from its place on the screen.
        let row = &g.rows[1];
        let glyph = &row.glyphs[4];
        let c = g.cursor_from_pos(Vec2::new(glyph.pos.x + 0.2, row.rect.center().y));
        assert_eq!(c.ccursor.index, g.rows[0].glyphs.len() + 4);
    }
}

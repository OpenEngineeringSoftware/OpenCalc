//! Bold, italic, underline and colour for text regions. Bold and italic are real
//! faces (Inter Bold, Italic and Bold Italic), so nothing is slanted or smeared.

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontFamily, FontId, Stroke};
use opencalc_core::document::{FontStyle, Run, RunStyle};

/// The smallest a shrinking line becomes, as a fraction of its size.
pub const MIN_SHRINK: f32 = 0.5;

/// Lay out a block's text at `zoom` for `wrap` points of width. `build` makes the job for a
/// scale (of the text's size) and a width. The text is laid out at the reference zoom and drawn
/// scaled (see `text_zoom`), so it breaks, is cut, ends in an ellipsis or shrinks the same at
/// every zoom. A line that does not wrap and is set to shrink is made smaller until it fits,
/// down to [`MIN_SHRINK`], and ends in an ellipsis if it still does not fit.
pub fn lay_out(
    painter: &eframe::egui::Painter,
    style: FontStyle,
    zoom: f32,
    wrap: f32,
    build: impl Fn(f32, f32) -> LayoutJob,
) -> std::sync::Arc<eframe::egui::Galley> {
    painter.fonts(|f| lay_out_in(f, style, zoom, wrap, build))
}

/// [`lay_out`] with the fonts in hand.
fn lay_out_in(
    fonts: &eframe::egui::epaint::text::Fonts,
    style: FontStyle,
    zoom: f32,
    wrap: f32,
    build: impl Fn(f32, f32) -> LayoutJob,
) -> std::sync::Arc<eframe::egui::Galley> {
    let k = crate::text_zoom::reference_zoom(fonts) / zoom;
    let reference = at_reference(fonts, style, wrap * k, |scale, width| {
        build(scale * k, width)
    });
    crate::text_zoom::rescaled(fonts, &reference, 1.0 / k)
}

/// [`lay_out`] at the reference zoom, where `build` and `wrap` already are.
fn at_reference(
    fonts: &eframe::egui::epaint::text::Fonts,
    style: FontStyle,
    wrap: f32,
    build: impl Fn(f32, f32) -> LayoutJob,
) -> std::sync::Arc<eframe::egui::Galley> {
    use opencalc_core::document::TextOverflow;
    if style.wrap || style.overflow != TextOverflow::Shrink {
        return fonts.layout_job(build(1.0, wrap));
    }
    // Glyph widths do not scale exactly with the size (they are rounded to whole pixels), so
    // one proportional step can leave the line a little too wide: step again until it fits.
    let mut scale = 1.0_f32;
    let mut galley = fonts.layout_job(build(scale, f32::INFINITY));
    for _ in 0..6 {
        let width = galley.size().x;
        if width <= wrap {
            return galley;
        }
        if scale <= MIN_SHRINK {
            break;
        }
        scale = (scale * wrap / width * 0.97).max(MIN_SHRINK);
        galley = fonts.layout_job(build(scale, f32::INFINITY));
    }
    if galley.size().x <= wrap {
        return galley;
    }
    let mut job = build(scale, wrap);
    job.wrap.overflow_character = Some('…');
    fonts.layout_job(job)
}

/// egui's name for where lines sit.
pub fn halign(align: opencalc_core::document::TextAlign) -> eframe::egui::Align {
    use opencalc_core::document::TextAlign;
    match align {
        TextAlign::Left => eframe::egui::Align::LEFT,
        TextAlign::Centre => eframe::egui::Align::Center,
        TextAlign::Right => eframe::egui::Align::RIGHT,
    }
}

/// How far across a text area of width `wrap` the lines are drawn from: egui lays aligned
/// lines out about the point they are drawn at, so centred text is drawn from the middle
/// and right text from the right edge.
pub fn across(align: opencalc_core::document::TextAlign, wrap: f32) -> f32 {
    use opencalc_core::document::TextAlign;
    match align {
        TextAlign::Left => 0.0,
        TextAlign::Centre => wrap / 2.0,
        TextAlign::Right => wrap,
    }
}

/// The font at `size` points in the given weight and slant.
pub fn font_for(size: f32, bold: bool, italic: bool) -> FontId {
    let family = match (bold, italic) {
        (false, false) => FontFamily::Proportional,
        (true, false) => FontFamily::Name(crate::fonts::BOLD.into()),
        (false, true) => FontFamily::Name(crate::fonts::ITALIC.into()),
        (true, true) => FontFamily::Name(crate::fonts::BOLD_ITALIC.into()),
    };
    FontId::new(size, family)
}

/// The font for a text region of this style at `size` points.
pub fn font_id(size: f32, style: FontStyle) -> FontId {
    font_for(size, style.bold, style.italic)
}

/// Colour behind stretches of a laid-out text: `marks` are `(start, end, colour)` in
/// characters. Sections are split where a mark starts or ends.
pub fn shade(job: &mut LayoutJob, marks: &[(usize, usize, Color32)]) {
    let starts: Vec<usize> = job
        .text
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(job.text.len()))
        .collect();
    let byte = |c: usize| starts[c.min(starts.len() - 1)];
    let mut cuts: Vec<usize> = marks
        .iter()
        .flat_map(|(a, b, _)| [byte(*a), byte(*b)])
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut sections = Vec::with_capacity(job.sections.len() + cuts.len());
    for section in job.sections.drain(..) {
        let mut from = section.byte_range.start;
        let first = from;
        let pieces: Vec<usize> = cuts
            .iter()
            .copied()
            .filter(|c| *c > first && *c < section.byte_range.end)
            .chain(std::iter::once(section.byte_range.end))
            .collect();
        for to in pieces {
            let mut piece = section.clone();
            piece.byte_range = from..to;
            if from != first {
                piece.leading_space = 0.0;
            }
            if let Some((_, _, colour)) = marks
                .iter()
                .find(|(a, b, _)| byte(*a) <= from && to <= byte(*b))
            {
                piece.format.background = *colour;
            }
            sections.push(piece);
            from = to;
        }
    }
    job.sections = sections;
}

/// A text size in points as the size of the page's own units (1/96 inch).
pub fn points_to_units(pt: f32) -> f32 {
    pt * 96.0 / 72.0
}

fn format(size: f32, zoom: f32, base: FontStyle, run: RunStyle, colour: Color32) -> TextFormat {
    // A run's own size is in points; the normal size is already scaled by the zoom.
    let size = run
        .size
        .map_or(size, |pt| points_to_units(f32::from(pt)) * zoom);
    let colour = run.colour.map_or(colour, |c| {
        let [r, g, b, a] = c.resolve(colour.to_array());
        Color32::from_rgba_unmultiplied(r, g, b, a)
    });
    TextFormat {
        font_id: font_for(size, base.bold || run.bold, base.italic || run.italic),
        color: colour,
        underline: if run.underline {
            Stroke::new((size / 14.0).max(1.0), colour)
        } else {
            Stroke::NONE
        },
        ..Default::default()
    }
}

/// `text` laid out with styled stretches (`runs`, in characters from the start;
/// characters after the last run are plain), wrapped at `wrap` points.
pub fn job_runs(
    text: &str,
    style: FontStyle,
    runs: &[Run],
    size: f32,
    zoom: f32,
    colour: Color32,
    wrap: f32,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    // Where each character starts, so a run's length in characters finds its bytes.
    let starts: Vec<usize> = text
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(text.len()))
        .collect();
    let chars = starts.len() - 1;
    let mut at = 0;
    for run in runs {
        let end = (at + run.len as usize).min(chars);
        if end > at {
            job.append(
                &text[starts[at]..starts[end]],
                0.0,
                format(size, zoom, style, run.style, colour),
            );
            at = end;
        }
    }
    if at < chars || chars == 0 {
        job.append(
            &text[starts[at]..],
            0.0,
            format(size, zoom, style, RunStyle::default(), colour),
        );
    }
    job.wrap.max_width = wrap;
    job.halign = halign(style.align);
    if !style.wrap {
        // One line: the rest is cut at the edge, or ends in an ellipsis.
        job.wrap.max_rows = 1;
        job.wrap.overflow_character = match style.overflow {
            opencalc_core::document::TextOverflow::Ellipsis => Some('\u{2026}'),
            // (A shrinking line is measured and scaled by `lay_out`; this is only its start.)
            opencalc_core::document::TextOverflow::Cut
            | opencalc_core::document::TextOverflow::Shrink => None,
        };
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencalc_core::document::Colour;

    fn bold(len: u32) -> Run {
        Run {
            len,
            style: RunStyle {
                bold: true,
                ..RunStyle::default()
            },
        }
    }

    #[test]
    fn runs_split_the_text_into_sections_that_cover_all_of_it() {
        let job = job_runs(
            "héllo wörld",
            FontStyle::default(),
            &[bold(3)],
            14.0,
            1.0,
            Color32::BLACK,
            100.0,
        );
        let parts: Vec<&str> = job
            .sections
            .iter()
            .map(|s| &job.text[s.byte_range.clone()])
            .collect();
        assert_eq!(parts, ["hél", "lo wörld"]);
        assert_eq!(
            job.sections[0].format.font_id.family,
            FontFamily::Name(crate::fonts::BOLD.into())
        );
    }

    #[test]
    fn runs_longer_than_the_text_and_empty_text_are_safe() {
        let j = job_runs(
            "ab",
            FontStyle::default(),
            &[bold(9)],
            14.0,
            1.0,
            Color32::BLACK,
            50.0,
        );
        assert_eq!(j.sections.len(), 1);
        let j = job_runs(
            "",
            FontStyle::default(),
            &[bold(3)],
            14.0,
            1.0,
            Color32::BLACK,
            50.0,
        );
        assert_eq!(j.text, "");
    }

    #[test]
    fn the_region_style_and_a_run_add_up() {
        let style = FontStyle {
            italic: true,
            ..FontStyle::default()
        };
        let j = job_runs("ab", style, &[bold(2)], 14.0, 1.0, Color32::BLACK, 50.0);
        assert_eq!(
            j.sections[0].format.font_id.family,
            FontFamily::Name(crate::fonts::BOLD_ITALIC.into())
        );
    }

    #[test]
    fn colour_and_underline_come_from_the_run() {
        let run = Run {
            len: 2,
            style: RunStyle {
                underline: true,
                colour: Some(Colour::rgb(0x15, 0x65, 0xC0)),
                ..RunStyle::default()
            },
        };
        let j = job_runs(
            "ab",
            FontStyle::default(),
            &[run],
            14.0,
            1.0,
            Color32::BLACK,
            50.0,
        );
        assert_eq!(
            j.sections[0].format.color,
            Color32::from_rgb(0x15, 0x65, 0xC0)
        );
        assert_ne!(j.sections[0].format.underline, Stroke::NONE);
    }

    #[test]
    fn a_run_size_is_in_points_and_follows_the_zoom_and_white_is_a_colour() {
        let run = Run {
            len: 2,
            style: RunStyle {
                size: Some(18),
                colour: Some(Colour::rgb(255, 255, 255)),
                ..RunStyle::default()
            },
        };
        for zoom in [1.0, 2.0] {
            let j = job_runs(
                "abcd",
                FontStyle::default(),
                &[run],
                13.0 * zoom,
                zoom,
                Color32::BLACK,
                50.0,
            );
            // 18 pt is 24 page units; the plain rest keeps the normal size.
            assert_eq!(j.sections[0].format.font_id.size, 24.0 * zoom);
            assert_eq!(j.sections[0].format.color, Color32::WHITE);
            assert_eq!(j.sections[1].format.font_id.size, 13.0 * zoom);
        }
    }

    #[test]
    fn a_line_that_is_cut_shrunk_or_ends_in_an_ellipsis_looks_the_same_at_every_zoom() {
        use eframe::egui::epaint::text::Fonts;
        use opencalc_core::document::{TextAlign, TextOverflow};
        let text = "Project: Extension to the plant room, second floor";
        // (letters, and where each is, in page units)
        let shape = |fonts: &Fonts, style: FontStyle, zoom: f32| {
            let g = lay_out_in(fonts, style, zoom, 180.0 * zoom, |s, w| {
                job_runs(
                    text,
                    style,
                    &[],
                    13.0 * zoom * s,
                    zoom * s,
                    Color32::BLACK,
                    w,
                )
            });
            let row = &g.rows[0];
            let letters: String = row.glyphs.iter().map(|g| g.chr).collect();
            let at: Vec<f32> = row.glyphs.iter().map(|g| g.pos.x / zoom).collect();
            (g.rows.len(), letters, at, g.size().y / zoom)
        };
        for ppp in [1.0, 1.5] {
            let fonts = Fonts::new(ppp, 8192, crate::fonts::definitions());
            for overflow in [
                TextOverflow::Cut,
                TextOverflow::Ellipsis,
                TextOverflow::Shrink,
            ] {
                for align in [TextAlign::Left, TextAlign::Centre] {
                    let style = FontStyle {
                        wrap: false,
                        overflow,
                        align,
                        ..FontStyle::default()
                    };
                    let first = shape(&fonts, style, 1.0);
                    assert_eq!(first.0, 1, "one line");
                    if overflow == TextOverflow::Ellipsis {
                        assert!(first.1.ends_with('…'), "{}", first.1);
                    }
                    for zoom in (0..30).map(|i| 0.5 + i as f32 * 0.0731) {
                        let here = shape(&fonts, style, zoom);
                        let at = format!("{overflow:?} {align:?} zoom {zoom} at {ppp}");
                        assert_eq!(here.1, first.1, "{at}");
                        for (a, b) in here.2.iter().zip(&first.2) {
                            // Each letter is snapped to this zoom's pixels and to 100 %'s.
                            let px = 0.51 / (zoom * ppp) + 0.51 / ppp;
                            assert!((a - b).abs() <= px, "{a} against {b}, {at}");
                        }
                        assert!(
                            (here.3 - first.3).abs() <= 0.51 / (zoom * ppp) + 0.51 / ppp,
                            "{at}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn shading_splits_sections_at_the_marks_and_keeps_their_styles() {
        let mut job = job_runs(
            "héllo wörld",
            FontStyle::default(),
            &[bold(3)],
            14.0,
            1.0,
            Color32::BLACK,
            100.0,
        );
        shade(&mut job, &[(2, 7, Color32::YELLOW)]);
        let parts: Vec<(&str, bool, bool)> = job
            .sections
            .iter()
            .map(|s| {
                (
                    &job.text[s.byte_range.clone()],
                    s.format.background == Color32::YELLOW,
                    s.format.font_id.family != FontFamily::Proportional,
                )
            })
            .collect();
        assert_eq!(
            parts,
            [
                ("hé", false, true),
                ("l", true, true),
                ("lo w", true, false),
                ("örld", false, false)
            ]
        );
    }
}

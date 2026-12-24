//! A typeset layout drawn at another size: made once at the reference zoom and scaled to the
//! zoom it is drawn at, so a formula's pieces keep their places as the page is zoomed (see
//! `text_zoom`).

use eframe::egui::epaint::text::Fonts;
use eframe::egui::{Pos2, Rect};

use super::source::{Mark, MarkKind};
use super::{Layout, Op};

/// `r` `f` times as large, about the origin.
pub fn rect(r: Rect, f: f32) -> Rect {
    Rect::from_min_max(
        Pos2::new(r.min.x * f, r.min.y * f),
        Pos2::new(r.max.x * f, r.max.y * f),
    )
}

impl Layout {
    /// This layout `f` times as large, with every letter where it has it, scaled.
    pub fn scaled(&self, fonts: &Fonts, f: f32) -> Layout {
        let ops = self
            .ops
            .iter()
            .map(|op| match op {
                Op::Text { at, galley } => Op::Text {
                    at: *at * f,
                    galley: crate::text_zoom::rescaled(fonts, galley, f),
                },
                Op::Line { a, b } => Op::Line {
                    a: *a * f,
                    b: *b * f,
                },
            })
            .collect();
        Layout {
            w: self.w * f,
            h: self.h * f,
            baseline: self.baseline * f,
            ops,
            marks: self.marks.iter().map(|m| m.scaled(f)).collect(),
            first_line: self.first_line * f,
        }
    }
}

impl Mark {
    fn scaled(&self, f: f32) -> Mark {
        let kind = match &self.kind {
            MarkKind::Glyphs(xs) => MarkKind::Glyphs(xs.iter().map(|x| x * f).collect()),
            other => other.clone(),
        };
        Mark {
            key: self.key,
            rect: rect(self.rect, f),
            kind,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Typesetter;
    use eframe::egui::Color32;
    use opencalc_core::parser::parse;

    fn fonts(ppp: f32) -> Fonts {
        Fonts::new(ppp, 8192, crate::fonts::definitions())
    }

    /// Where each piece of `src` is drawn, and the layout's size, in page units at `zoom`.
    fn pieces(fonts: &Fonts, src: &str, zoom: f32) -> (Vec<(f32, f32)>, f32, f32) {
        let rz = crate::text_zoom::reference_zoom(fonts);
        let lay = Typesetter::new(fonts, Color32::BLACK)
            .layout(&parse(src), 15.0 * rz)
            .scaled(fonts, zoom / rz);
        let at = lay
            .ops
            .iter()
            .map(|op| match op {
                Op::Text { at, .. } => (at.x / zoom, at.y / zoom),
                Op::Line { a, .. } => (a.x / zoom, a.y / zoom),
            })
            .collect();
        (at, lay.w / zoom, lay.h / zoom)
    }

    #[test]
    fn a_formula_keeps_its_shape_and_size_at_every_zoom_and_screen() {
        let src = "q := U * A * (T_i - T_o) / (1 + sqrt(x^2 + 1))";
        let same = |a: &(Vec<(f32, f32)>, f32, f32), b: &(Vec<(f32, f32)>, f32, f32), by: f32| {
            a.0.len() == b.0.len()
                && a.0
                    .iter()
                    .zip(&b.0)
                    .all(|(p, q)| (p.0 - q.0).abs() <= by && (p.1 - q.1).abs() <= by)
                && (a.1 - b.1).abs() <= by
                && (a.2 - b.2).abs() <= by
        };
        let first = pieces(&fonts(1.0), src, 1.0);
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            let fonts = fonts(ppp);
            let at_100 = pieces(&fonts, src, 1.0);
            // On another screen, egui rounds sizes to 1/32 of a point: a fraction of a pixel.
            assert!(same(&at_100, &first, 0.05), "screen {ppp}");
            for zoom in (0..40).map(|i| 0.5 + i as f32 * 0.0613) {
                // On one screen, every zoom is the same layout, scaled.
                let here = pieces(&fonts, src, zoom);
                assert!(same(&here, &at_100, 1e-3), "zoom {zoom} on screen {ppp}");
            }
        }
    }

    #[test]
    fn egui_alone_moves_the_pieces_as_the_zoom_changes() {
        // What scaling is for: typeset at each zoom, the pieces drift apart.
        let fonts = fonts(1.0);
        let lay = |zoom: f32| {
            Typesetter::new(&fonts, Color32::BLACK)
                .layout(&parse("q := U * A * (T_i - T_o)"), 15.0 * zoom)
        };
        let widths: Vec<f32> = (0..40)
            .map(|i| 0.5 + i as f32 * 0.0613)
            .map(|z| lay(z).w / z)
            .collect();
        let spread = widths
            .iter()
            .fold(0.0_f32, |m, w| m.max((w - widths[0]).abs()));
        assert!(spread > 1.0, "{widths:?}");
    }
}

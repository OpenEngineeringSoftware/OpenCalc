//! Small pictures of a worksheet's pages, for the Pages tab of the left panel.
//!
//! A copy of the worksheet is calculated and drawn on a thread of its own, by the
//! same code as the export, so the window never waits and what the picture shows is
//! what would print. Editing is not followed frame by frame: a picture is asked for
//! once the worksheet has been still for a moment, and the last good pictures stay
//! on show until the new ones arrive.

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use opencalc_core::document::Worksheet;
use opencalc_core::eval::evaluate_all;
use opencalc_core::registry::UnitRegistry;

use crate::export::{render_pages, Source};
use crate::theme::Theme;

/// Pixels per document unit: a page is about 190 pixels wide.
const SCALE: f32 = 0.24;
/// How long the worksheet must have been unchanged before it is drawn again.
const STILL: f64 = 0.5;

/// What the pictures were made from: the worksheet's revision.
type Stamp = u64;

struct Job {
    sheet: u32,
    stamp: Stamp,
    doc: Worksheet,
}

struct Done {
    sheet: u32,
    stamp: Stamp,
    images: Result<Vec<ColorImage>, String>,
}

#[derive(Default)]
struct Inner {
    /// The worksheet the pictures belong to.
    sheet: Option<u32>,
    ready: Vec<TextureHandle>,
    /// The revision last handed to the worker.
    requested: Option<Stamp>,
    /// The latest revision seen, and when it was first seen.
    seen: Option<Stamp>,
    seen_at: f64,
}

struct Worker {
    to: Sender<Job>,
    from: Mutex<Receiver<Done>>,
}

/// The page pictures of the worksheet being shown. Shared by reference, like the
/// Home page's thumbnails: asking never needs `&mut`.
#[derive(Default)]
pub struct PageThumbs {
    inner: Mutex<Inner>,
    worker: OnceLock<Worker>,
}

impl PageThumbs {
    /// The pictures of `doc`'s pages, one per page, as far as they are ready. They
    /// may be of an earlier revision while the new ones are being drawn.
    pub fn pages(&self, ctx: &Context, sheet: u32, doc: &Worksheet) -> Vec<TextureHandle> {
        let worker = self.worker.get_or_init(|| spawn(ctx.clone()));
        let Ok(mut inner) = self.inner.lock() else {
            return Vec::new();
        };
        let now = ctx.input(|i| i.time);
        if inner.sheet != Some(sheet) {
            *inner = Inner {
                sheet: Some(sheet),
                ..Inner::default()
            };
        }
        if let Ok(from) = worker.from.lock() {
            while let Ok(done) = from.try_recv() {
                if done.sheet == sheet && inner.requested == Some(done.stamp) {
                    if let Ok(images) = done.images {
                        inner.ready = images
                            .into_iter()
                            .enumerate()
                            .map(|(k, image)| {
                                ctx.load_texture(
                                    format!("page-{sheet}-{k}"),
                                    image,
                                    TextureOptions::LINEAR,
                                )
                            })
                            .collect();
                    }
                }
            }
        }
        let stamp = doc.revision();
        if inner.seen != Some(stamp) {
            inner.seen = Some(stamp);
            inner.seen_at = now;
        }
        if inner.requested != Some(stamp) {
            let waited = now - inner.seen_at;
            if waited >= STILL {
                inner.requested = Some(stamp);
                let _ = worker.to.send(Job {
                    sheet,
                    stamp,
                    doc: doc.clone(),
                });
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(STILL - waited));
            }
        }
        inner.ready.clone()
    }
}

fn spawn(ctx: Context) -> Worker {
    let (to, jobs) = channel::<Job>();
    let (done, from) = channel::<Done>();
    // Calculating a worksheet can recurse deeply: give the thread the stack the
    // evaluator is sized for.
    let _ = std::thread::Builder::new()
        .name("page-thumbnails".to_owned())
        .stack_size(opencalc_core::worker::EVAL_STACK)
        .spawn(move || {
            while let Ok(mut job) = jobs.recv() {
                // Only the newest request is worth drawing.
                while let Ok(newer) = jobs.try_recv() {
                    job = newer;
                }
                let images = render(&job.doc);
                let sent = done.send(Done {
                    sheet: job.sheet,
                    stamp: job.stamp,
                    images,
                });
                if sent.is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
    Worker {
        to,
        from: Mutex::new(from),
    }
}

/// Every page of `doc`, small.
fn render(doc: &Worksheet) -> Result<Vec<ColorImage>, String> {
    let units = doc.units().unwrap_or_else(|_| UnitRegistry::builtin());
    let output = evaluate_all(&doc.math_regions(), &doc.plot_inputs(), &units);
    let theme = Theme::paper();
    let source = Source {
        doc,
        output: &output,
        theme: &theme,
    };
    let mut images = Vec::new();
    render_pages(&source, SCALE, |_, image, _| {
        images.push(ColorImage::from_rgb(
            [image.width, image.height],
            &image.rgb(),
        ));
        Ok(())
    })?;
    Ok(images)
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencalc_core::document::{Point, RegionKind};
    use opencalc_core::edit::Edit;

    #[test]
    fn every_page_is_drawn_small_and_the_first_has_something_on_it() {
        let mut doc = Worksheet::new("t");
        let (_, h) = doc.page().size();
        for (n, y) in [80.0, h + 200.0].into_iter().enumerate() {
            let r = doc.new_region(RegionKind::math("F := 10 kN"), Point::new(80.0, y));
            doc.apply(Edit::InsertRegions {
                regions: vec![(n, r)],
            })
            .unwrap();
        }
        let pages = render(&doc).expect("drawn");
        assert_eq!(pages.len(), 2);
        let (w, h) = (pages[0].size[0], pages[0].size[1]);
        assert!(w > 150 && h > w, "a portrait page: {w} by {h}");
        let dark = pages[0]
            .pixels
            .iter()
            .filter(|p| p.r() < 128 && p.g() < 128 && p.b() < 128)
            .count();
        assert!(dark > 10, "the equation is on the page: {dark} dark pixels");
    }
}

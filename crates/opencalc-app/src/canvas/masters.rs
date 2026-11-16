//! Page masters on the page: what each page's master holds, painted behind the page's own
//! blocks. A master is the same in Draft and Render view and in an export, cannot be
//! selected from a page, and (see `PAGE_MASTERS.md`) is edited in its own view.

use eframe::egui::{Painter, Pos2, Rect, Ui, Vec2};
use opencalc_core::document::{MasterId, Region, RegionId};

use super::adapt::Sizes;
use super::{hit, page, paint, CanvasView, Env};

/// Paint the master of page `k` (from 0) onto `page`, the page's rectangle on the screen
/// drawn at `zoom`. Does nothing for a page that uses no master.
pub fn paint_page(
    ui: &Ui,
    painter: &Painter,
    env: &Env,
    k: usize,
    on: (Rect, f32),
) -> Vec<(RegionId, Vec2)> {
    let (page, zoom) = on;
    let Some(master) = opencalc_core::document::master_choice_for_page(env.page_masters, k)
        .and_then(|id| env.masters.iter().find(|m| m.id == id))
    else {
        return Vec::new();
    };
    // Nothing of a master reaches past its page.
    let clipped = painter.with_clip_rect(page.intersect(painter.clip_rect()));
    env.on_page.set(Some(k + 1));
    let mut measured = Vec::new();
    for r in hit::back_to_front(&master.regions) {
        let top_left = page.min + Vec2::new(r.pos.x, r.pos.y) * zoom;
        let size = paint::region(ui, &clipped, env, r, top_left, zoom, false);
        measured.push((r.id, size));
    }
    env.on_page.set(None);
    measured
}

/// The block of a page's master under `doc` (a point in document space), and its master:
/// what a double click there opens for editing. None when the point is not on master content,
/// or a master is already being edited.
pub(super) fn block_at(
    env: &Env,
    sizes: &Sizes,
    pages: usize,
    doc: Pos2,
) -> Option<(MasterId, RegionId)> {
    if env.master_view {
        return None;
    }
    let k = page::page_at(&env.page, doc.y, pages);
    let corner = page::page_rect(&env.page, k).min;
    let master = opencalc_core::document::master_choice_for_page(env.page_masters, k)
        .and_then(|id| env.masters.iter().find(|m| m.id == id))?;
    let local = Pos2::new(doc.x - corner.x, doc.y - corner.y);
    hit::hit_test(&master.regions, sizes, local).map(|r| (master.id, r))
}

/// How many pages the canvas shows, and what `{page}` and `{pages}` mean while it paints.
/// Pages exist as far down as content reaches and as far as the worksheet's own count; a
/// master being edited is one page, shown as page 1 of the document's pages.
pub(super) fn count_pages(env: &Env, regions: &[Region], sizes: &Sizes) -> usize {
    if env.master_view {
        env.page_count.set(env.min_pages);
        env.on_page.set(Some(1));
        return 1;
    }
    let pages = page::pages_needed(
        &env.page,
        page::content_bottom(regions, sizes),
        env.min_pages,
    );
    env.page_count.set(pages);
    pages
}

/// Every visible page's master, behind the blocks. Not while a master is being edited:
/// its blocks are then the ones painted.
pub(super) fn paint_all(
    ui: &Ui,
    painter: &Painter,
    env: &Env,
    on: (&CanvasView, Pos2, Rect),
    pages: usize,
    sizes: &mut Sizes,
) {
    let (view, origin, viewport) = on;
    if env.master_view {
        return;
    }
    for k in 0..pages {
        let page = view.rect_to_screen(page::page_rect(&env.page, k), origin);
        if page.intersects(viewport) {
            sizes.extend(paint_page(ui, painter, env, k, (page, view.zoom)));
        }
    }
}

//! Page masters on the page: what each page's master holds, painted behind the page's own
//! blocks. A master is the same in Draft and Render view and in an export, cannot be
//! selected from a page, and (see `PAGE_MASTERS.md`) is edited in its own view.

use eframe::egui::{Painter, Rect, Ui, Vec2};

use super::{hit, paint, Env};

/// Paint the master of page `k` (from 0) onto `page`, the page's rectangle on the screen
/// drawn at `zoom`. Does nothing for a page that uses no master.
pub fn paint_page(ui: &Ui, painter: &Painter, env: &Env, k: usize, on: (Rect, f32)) {
    let (page, zoom) = on;
    let Some(master) = env
        .page_masters
        .get(k)
        .copied()
        .flatten()
        .and_then(|id| env.masters.iter().find(|m| m.id == id))
    else {
        return;
    };
    // Nothing of a master reaches past its page.
    let clipped = painter.with_clip_rect(page.intersect(painter.clip_rect()));
    env.on_page.set(Some(k + 1));
    for r in hit::back_to_front(&master.regions) {
        let top_left = page.min + Vec2::new(r.pos.x, r.pos.y) * zoom;
        paint::region(ui, &clipped, env, r, top_left, zoom, false);
    }
    env.on_page.set(None);
}

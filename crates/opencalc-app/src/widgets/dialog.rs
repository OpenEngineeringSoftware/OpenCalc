//! Dialogs and group boxes, copied from OpenDraft's `widgets/containers.rs`: one window
//! style for every dialog, so they all open in the same place with the same header.

use eframe::egui::{self, Align2, CornerRadius, FontId, Margin, Rect, Sense, Stroke, Ui};

use crate::icons;
use crate::theme::{metrics, type_size, Theme};

/// Height of a dialog's header row.
const HEADER: f32 = 36.0;

/// A dialog window with a themed header (left-aligned title and a close button), a divider and
/// a padded body. Draggable, not resizable, and centred each time it opens. It is held by its
/// top-left corner, so content that grows or shrinks moves the bottom edge only. Sets
/// `*open = false` when closed with the X button or Escape. Returns the closure's result while
/// the dialog is visible.
pub fn dialog<R>(
    ctx: &egui::Context,
    theme: &Theme,
    title: &str,
    open: &mut bool,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let radius = metrics::RADIUS + 3;
    let frame = egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.border))
        .corner_radius(CornerRadius::same(radius))
        .shadow(ctx.style().visuals.window_shadow);
    let mut close = false;
    let mut close_rect = Rect::NOTHING;
    let mut header_rect = Rect::NOTHING;

    let window_id = egui::Id::new(title);
    let layer_id = egui::LayerId::new(egui::Order::Middle, window_id);
    let was_visible = ctx.memory(|memory| memory.areas().visible_last_frame(&layer_id));
    let mut window = egui::Window::new(title)
        .title_bar(false)
        .frame(frame)
        .resizable(false)
        .collapsible(false);
    // Its size as last laid out, and the size it was last centred by. Positions are remembered
    // by title, so a dialog that reappears is put back in the middle, and kept being centred
    // until the size it was centred by is the size it turned out to be. `current_pos` (not an
    // anchor) keeps it draggable once it has settled.
    let size_id = egui::Id::new(("dialog_size", title));
    let centred_id = egui::Id::new(("dialog_centred_by", title));
    let settled_id = egui::Id::new(("dialog_settled", title));
    let known = ctx.data(|d| d.get_temp::<egui::Vec2>(size_id));
    let centred_by = ctx.data(|d| d.get_temp::<egui::Vec2>(centred_id));
    let settled = was_visible && ctx.data(|d| d.get_temp::<bool>(settled_id)) == Some(true);
    if !settled {
        let size = known.unwrap_or(egui::vec2(width, 400.0));
        window = window.current_pos(ctx.screen_rect().center() - size / 2.0);
        ctx.data_mut(|d| {
            d.insert_temp(centred_id, size);
            d.insert_temp(settled_id, was_visible && known == centred_by);
        });
    }

    let result = window
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            ui.set_width(width);

            // The header's row is only reserved here. It is drawn once the body has made the
            // window as wide as it is going to be, so the close button is always at the
            // window's corner, whatever the content.
            let top_left = ui.cursor().min;
            let backdrop = ui.painter().add(egui::Shape::Noop);
            ui.allocate_space(egui::vec2(width, HEADER));
            let (_, divider) = ui.allocate_space(egui::vec2(width, 1.0));

            let body = egui::Frame::new()
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing =
                        egui::vec2(metrics::SPACING, metrics::SPACING / 2.0);
                    ui.set_width(width - 32.0);
                    add_contents(ui)
                })
                .inner;

            let full = ui.min_rect().width().max(width);
            header_rect = Rect::from_min_size(top_left, egui::vec2(full, HEADER));
            ui.painter().set(
                backdrop,
                egui::epaint::RectShape::filled(
                    header_rect,
                    CornerRadius {
                        nw: radius,
                        ne: radius,
                        sw: 0,
                        se: 0,
                    },
                    theme.raised,
                ),
            );
            ui.painter().rect_filled(
                Rect::from_min_size(divider.min, egui::vec2(full, 1.0)),
                0.0,
                theme.border,
            );
            ui.painter().text(
                header_rect.left_center() + egui::vec2(16.0, 0.0),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(type_size::BODY + 0.5),
                theme.text,
            );
            let mut corner = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_max(
                        header_rect.min,
                        header_rect.max - egui::vec2(6.0, 0.0),
                    ))
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            let (rect, response) = corner.allocate_exact_size(
                egui::vec2(metrics::CONTROL_HEIGHT, metrics::CONTROL_HEIGHT),
                Sense::click(),
            );
            if response.hovered() {
                corner.painter().rect_filled(
                    rect,
                    CornerRadius::same(metrics::RADIUS),
                    theme.raised_high,
                );
            }
            corner.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                icons::CLOSE,
                FontId::proportional(16.0),
                theme.text,
            );
            close_rect = rect;
            close |= response.on_hover_text("Close").clicked();
            body
        })
        .and_then(|response| {
            ctx.data_mut(|d| d.insert_temp(size_id, response.response.rect.size()));
            response.inner
        });

    // Where the header and its close button ended up, for the tests below.
    ctx.data_mut(|d| {
        d.insert_temp(
            egui::Id::new(("dialog_geometry", title)),
            (header_rect, close_rect),
        );
    });
    if close
        || (ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !ctx.memory(|m| m.any_popup_open()))
    {
        *open = false;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::PaletteKey;

    /// Run a dialog three times in a fresh context and say where its window, header and close
    /// button are.
    fn lay_out(declared: f32, content: f32) -> (Rect, Rect, Rect) {
        let ctx = egui::Context::default();
        let theme = Theme::palette(PaletteKey::Neutral);
        crate::fonts::install(&ctx);
        let mut open = true;
        for _ in 0..3 {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 1000.0),
                )),
                ..Default::default()
            };
            let _ = ctx.run(raw, |ctx| {
                dialog(ctx, &theme, "Test dialog", &mut open, declared, |ui| {
                    ui.allocate_space(egui::vec2(content, 20.0));
                });
            });
        }
        let window = ctx
            .memory(|m| m.area_rect(egui::Id::new("Test dialog")))
            .expect("the dialog was shown");
        let (header, close) = ctx
            .data(|d| d.get_temp::<(Rect, Rect)>(egui::Id::new(("dialog_geometry", "Test dialog"))))
            .expect("the dialog says where its header is");
        (window, header, close)
    }

    /// The header runs the whole width of the window, and the close button sits at its right
    /// end, whatever the content does to the window's width.
    fn assert_header_fits(declared: f32, content: f32) {
        let (window, header, close) = lay_out(declared, content);
        assert!(
            (window.right() - header.right()).abs() <= 2.0,
            "declared {declared}, content {content}: window {window:?}, header {header:?}"
        );
        let gap = header.right() - close.right();
        assert!(
            gap > 0.0 && gap <= 12.0,
            "the close button is {gap} from the corner"
        );
        assert!((window.left() - header.left()).abs() <= 2.0);
    }

    #[test]
    fn the_close_button_sits_at_the_corner_whatever_the_content() {
        assert_header_fits(420.0, 100.0);
        assert_header_fits(420.0, 420.0 - 32.0);
        assert_header_fits(420.0, 1000.0);
    }

    #[test]
    fn it_is_centred_once_it_has_been_laid_out() {
        let (window, _, _) = lay_out(420.0, 100.0);
        assert!((window.center().x - 800.0).abs() < 2.0, "{window:?}");
        assert!((window.center().y - 500.0).abs() < 2.0, "{window:?}");
    }
}

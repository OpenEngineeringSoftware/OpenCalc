//! A text block's height: as tall as its text, or a set height (a band, a box), and where the
//! text sits in a block that is taller than it needs. Everything is an edit, so it undoes.

use eframe::egui::{self, RichText, Ui};
use opencalc_core::document::{FontStyle, RegionId, Size, VerticalAlign, AUTO_HEIGHT};
use opencalc_core::edit::Edit;

use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::theme::type_size;
use crate::widgets;

/// The tallest a block may be set to, in document units.
const MAX_HEIGHT: f32 = 2000.0;

pub fn controls(ui: &mut Ui, state: &AppState, id: RegionId, out: &mut Vec<CanvasCmd>) {
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let Some(region) = sheet.doc.region(id) else {
        return;
    };
    let set = region.set_height();
    let width = region.size.w;
    let style = region.style;
    // What the block measures now, so switching a set height on keeps it as it is.
    let measured = sheet.canvas.sizes.get(&id).map_or(40.0, |s| s.y);
    let mut fixed = set.is_some();
    if ui
        .checkbox(&mut fixed, "Set height")
        .on_hover_text("Off: as tall as the text. On: at least this tall; drag the top or bottom edge, or type it.")
        .changed()
    {
        let h = if fixed { measured.round().max(2.0) } else { AUTO_HEIGHT };
        out.push(CanvasCmd::Edit(Edit::SetRegionSize {
            id,
            size: Size::new(width, h),
        }));
        out.push(CanvasCmd::Seal);
    }
    let Some(mut h) = set else {
        return;
    };
    let drag = egui::DragValue::new(&mut h)
        .range(2.0..=MAX_HEIGHT)
        .speed(1.0)
        .max_decimals(0);
    let r = widgets::number_field(ui, &state.theme, drag, "px");
    if r.changed() {
        out.push(CanvasCmd::Edit(Edit::SetRegionSize {
            id,
            size: Size::new(width, h),
        }));
        if !r.dragged() {
            out.push(CanvasCmd::Seal);
        }
    }
    ui.label(
        RichText::new("Text sits")
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
    ui.horizontal(|ui| {
        for valign in VerticalAlign::ALL {
            let on = style.valign == valign;
            if ui
                .add(egui::Button::new(valign.label()).selected(on))
                .clicked()
                && !on
            {
                out.push(CanvasCmd::Edit(Edit::SetFontStyle {
                    id,
                    style: FontStyle { valign, ..style },
                }));
                out.push(CanvasCmd::Seal);
            }
        }
    });
}

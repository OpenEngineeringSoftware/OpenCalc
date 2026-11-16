//! The Paragraph and Region groups of the Text and Data box tabs: where the lines sit across
//! and down the block, what a line that is too long does, the fill behind a text block, and
//! a set height (a band, a box). Every change is an edit, so it undoes.

use eframe::egui::{self, Ui};
use opencalc_core::document::{
    FontStyle, Region, RegionKind, Size, TextAlign, TextOverflow, VerticalAlign, AUTO_HEIGHT,
};
use opencalc_core::edit::Edit;

use super::kit;
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::icons;
use crate::theme::Theme;

/// The tallest a block may be set to, in document units.
const MAX_HEIGHT: f32 = 2000.0;

/// The one selected text block or data box, if it is free to change.
fn target(state: &AppState) -> Option<&Region> {
    let sheet = state.active_sheet()?;
    let [id] = sheet.canvas.selection.as_slice() else {
        return None;
    };
    let region = sheet.doc.region(*id)?;
    let fits = matches!(
        region.kind,
        RegionKind::Text { .. } | RegionKind::DataBox(_)
    );
    (fits && !region.locked).then_some(region)
}

fn set_style(out: &mut Vec<CanvasCmd>, region: &Region, style: FontStyle) {
    if style != region.style {
        out.push(CanvasCmd::Edit(Edit::SetFontStyle {
            id: region.id,
            style,
        }));
        out.push(CanvasCmd::Seal);
    }
}

fn align_icon(a: TextAlign) -> char {
    match a {
        TextAlign::Left => icons::ALIGN_LEFT,
        TextAlign::Centre => icons::ALIGN_CENTRE,
        TextAlign::Right => icons::ALIGN_RIGHT,
    }
}

fn valign_icon(v: VerticalAlign) -> char {
    match v {
        VerticalAlign::Top => icons::ALIGN_TOP,
        VerticalAlign::Middle => icons::ALIGN_MIDDLE,
        VerticalAlign::Bottom => icons::ALIGN_BOTTOM,
    }
}

/// Alignment across and down, wrapping, and what a line that does not fit does.
pub fn paragraph(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some(region) = target(state) else {
        return;
    };
    let style = region.style;
    kit::row(ui, |ui| {
        for align in TextAlign::ALL {
            let tip = format!("Align {}", align.label().to_lowercase());
            let on = style.align == align;
            if kit::toggle(ui, theme, align_icon(align), on, true, &tip).clicked() {
                set_style(out, region, FontStyle { align, ..style });
            }
        }
        ui.add_space(8.0);
        let set = region.set_height().is_some();
        for valign in VerticalAlign::ALL {
            let tip = if set {
                format!("Text sits at the {}", valign.label().to_lowercase())
            } else {
                "Set a height (Region group) to place the text up or down".to_owned()
            };
            let on = style.valign == valign;
            if kit::toggle(ui, theme, valign_icon(valign), on, set, &tip).clicked() && set {
                set_style(out, region, FontStyle { valign, ..style });
            }
        }
    });
    kit::row(ui, |ui| {
        let mut wrap = style.wrap;
        let tip = "Off: one line, cut at the edge of the block";
        if kit::check(ui, theme, &mut wrap, "Wrap text", tip).changed() {
            set_style(out, region, FontStyle { wrap, ..style });
        }
    });
    kit::labelled(ui, theme, "Too long", 56.0, |ui| {
        ui.add_enabled_ui(!style.wrap, |ui| {
            let picked = kit::choose(
                ui,
                theme,
                ("text-overflow", region.id.0),
                style.overflow,
                &TextOverflow::ALL,
                &|o| o.label().to_owned(),
            );
            if let Some(overflow) = picked {
                set_style(out, region, FontStyle { overflow, ..style });
            }
        })
        .response
        .on_disabled_hover_text("Turn Wrap text off to choose what a long line does");
    });
}

/// The fill behind a text block, and a set height.
pub fn block(ui: &mut Ui, state: &AppState, theme: &Theme, out: &mut Vec<CanvasCmd>) {
    let Some(region) = target(state) else {
        return;
    };
    let id = region.id;
    if matches!(region.kind, RegionKind::Text { .. }) {
        kit::labelled(ui, theme, "Fill", 46.0, |ui| {
            let auto = state.theme.surface.to_srgba_unmultiplied();
            let cid = egui::Id::new(("text-fill", id.0));
            let width = ui.available_width();
            if let Some(p) = kit::colour(ui, theme, cid, region.fill, auto, "No fill", width) {
                out.push(CanvasCmd::Edit(Edit::SetFill { id, fill: p.colour }));
                if p.done {
                    out.push(CanvasCmd::Seal);
                }
            }
        });
    }
    let Some(sheet) = state.active_sheet() else {
        return;
    };
    let set = region.set_height();
    let width = region.size.w;
    // What the block measures now, so switching a set height on keeps it as it is.
    let measured = sheet.canvas.sizes.get(&id).map_or(40.0, |s| s.y);
    kit::row(ui, |ui| {
        let mut fixed = set.is_some();
        let tip = "Off: as tall as the text. On: at least this tall; drag the top or bottom edge, or type it.";
        if kit::check(ui, theme, &mut fixed, "Set height", tip).changed() {
            let h = if fixed {
                measured.round().max(2.0)
            } else {
                AUTO_HEIGHT
            };
            out.push(CanvasCmd::Edit(Edit::SetRegionSize {
                id,
                size: Size::new(width, h),
            }));
            out.push(CanvasCmd::Seal);
        }
    });
    kit::labelled(ui, theme, "Height", 46.0, |ui| {
        let mut h = set.unwrap_or(measured.round());
        ui.add_enabled_ui(set.is_some(), |ui| {
            let drag = egui::DragValue::new(&mut h)
                .range(2.0..=MAX_HEIGHT)
                .speed(1.0)
                .max_decimals(0);
            let r = kit::number(ui, theme, drag, "px", 80.0);
            if r.changed() && set.is_some() {
                out.push(CanvasCmd::Edit(Edit::SetRegionSize {
                    id,
                    size: Size::new(width, h),
                }));
                if !r.dragged() {
                    out.push(CanvasCmd::Seal);
                }
            }
        });
    });
}

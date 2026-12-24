//! The Paragraph and Region groups of the Text and Data box tabs: where the lines sit across
//! the block and what a line that is too long does; the fill behind a text block, its height
//! (as tall as the text, or set: a band, a box) and where the text sits down a set height.
//! Every change is an edit, so it undoes.

use eframe::egui::{self, Ui};
use opencalc_core::document::{
    FontStyle, Region, RegionKind, Size, TextAlign, TextOverflow, VerticalAlign, AUTO_HEIGHT,
};
use opencalc_core::edit::Edit;

use super::kit;
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::icons;
use crate::ribbon::widgets::{self as w, Look};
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

/// Alignment across, wrapping, and what a line that does not fit does.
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

/// The fill behind a text block, its height, and where the text sits down a set height.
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
    let resize = |out: &mut Vec<CanvasCmd>, h: f32, done: bool| {
        out.push(CanvasCmd::Edit(Edit::SetRegionSize {
            id,
            size: Size::new(width, h),
        }));
        if done {
            out.push(CanvasCmd::Seal);
        }
    };
    // One field: the height it measures while Auto is lit; typing or dragging a number
    // sets that height, and Auto goes back to as tall as the text.
    kit::labelled(ui, theme, "Height", 46.0, |ui| {
        let mut h = set.unwrap_or(measured.round());
        let auto_w = w::small_width(ui, false, Some("Auto"));
        let drag = egui::DragValue::new(&mut h)
            .range(2.0..=MAX_HEIGHT)
            .speed(1.0)
            .max_decimals(0);
        let r = kit::number(ui, theme, drag, "px", ui.available_width() - auto_w - 6.0)
            .on_hover_text("Type or drag a height, or drag the block's top or bottom edge");
        if r.changed() {
            resize(out, h, !r.dragged());
        }
        let look = Look {
            enabled: true,
            active: set.is_none(),
        };
        let tip = "Auto: as tall as the text. Click again to keep the height it has now.";
        if w::small_button(ui, theme, look, None, Some("Auto"), auto_w)
            .on_hover_text(tip)
            .clicked()
        {
            let h = if set.is_none() {
                measured.round().max(2.0)
            } else {
                AUTO_HEIGHT
            };
            resize(out, h, true);
        }
    });
    let style = region.style;
    kit::labelled(ui, theme, "Vertical", 46.0, |ui| {
        let on = set.is_some();
        for valign in VerticalAlign::ALL {
            let tip = if on {
                format!("Text sits at the {}", valign.label().to_lowercase())
            } else {
                "Give the block a height (turn Auto off) to place the text up or down".to_owned()
            };
            let lit = style.valign == valign;
            if kit::toggle(ui, theme, valign_icon(valign), lit, on, &tip).clicked() && on {
                set_style(out, region, FontStyle { valign, ..style });
            }
        }
    });
}

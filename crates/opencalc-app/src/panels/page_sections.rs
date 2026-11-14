//! The Sections part of the Page setup window: named runs of pages that can have
//! their own header and footer. Every control pushes an `Edit::SetSections`.

use eframe::egui::{self, RichText};
use opencalc_core::document::{HeaderFooter, Section, MAX_SECTIONS, MAX_SECTION_NAME};
use opencalc_core::edit::Edit;

use super::page_setup::headers;
use crate::app::AppState;
use crate::canvas::CanvasCmd;
use crate::theme::type_size;

/// The page a new break starts on: just after the last one, and never the first page.
fn next_start(sections: &[Section]) -> usize {
    sections.last().map_or(1, |s| s.start_page + 1)
}

/// `sections` with the one at `i` changed by `f`.
fn changed(sections: &[Section], i: usize, f: impl FnOnce(&mut Section)) -> Edit {
    let mut next = sections.to_vec();
    if let Some(s) = next.get_mut(i) {
        f(s);
    }
    Edit::SetSections(next)
}

pub fn show(ui: &mut egui::Ui, state: &AppState, sections: &[Section], edits: &mut Vec<CanvasCmd>) {
    ui.add_space(8.0);
    ui.label(
        RichText::new("SECTIONS  (a named run of pages; {section} in a header shows its name)")
            .size(type_size::SMALL)
            .color(state.theme.text_weak),
    );
    let mut remove = None;
    for (i, s) in sections.iter().enumerate() {
        ui.horizontal(|ui| {
            ui.label("From page");
            let mut page = s.start_page + 1;
            let drag = ui.add(egui::DragValue::new(&mut page).range(2..=9999));
            if drag.changed() {
                let start = page.saturating_sub(1).max(1);
                edits.push(CanvasCmd::Edit(changed(sections, i, |s| {
                    s.start_page = start;
                })));
            }
            if drag.drag_stopped() || drag.lost_focus() {
                edits.push(CanvasCmd::Seal);
            }
            let mut name = s.name.clone();
            let field = ui.add(
                egui::TextEdit::singleline(&mut name)
                    .id_salt(("section-name", i))
                    .hint_text("name")
                    .desired_width(140.0)
                    .char_limit(MAX_SECTION_NAME),
            );
            if field.changed() {
                edits.push(CanvasCmd::Edit(changed(sections, i, |s| s.name = name)));
            }
            if field.lost_focus() {
                edits.push(CanvasCmd::Seal);
            }
            if ui.button("Remove").clicked() {
                remove = Some(i);
            }
        });
        let mut custom = s.headers.is_some();
        if ui.checkbox(&mut custom, "Own header and footer").changed() {
            edits.push(CanvasCmd::Edit(changed(sections, i, |s| {
                s.headers = custom.then(HeaderFooter::default);
            })));
            edits.push(CanvasCmd::Seal);
        }
        if let Some(own) = &s.headers {
            let commit = |h: HeaderFooter| changed(sections, i, |s| s.headers = Some(h));
            headers(ui, state, &format!("section-{i}"), own, &commit, edits);
        }
        ui.separator();
    }
    if let Some(i) = remove {
        let mut next = sections.to_vec();
        next.remove(i);
        edits.push(CanvasCmd::Edit(Edit::SetSections(next)));
        edits.push(CanvasCmd::Seal);
    }
    let room = sections.len() < MAX_SECTIONS;
    if ui
        .add_enabled(room, egui::Button::new("Add a section break"))
        .clicked()
    {
        let mut next = sections.to_vec();
        next.push(Section::new("", next_start(sections)));
        edits.push(CanvasCmd::Edit(Edit::SetSections(next)));
        edits.push(CanvasCmd::Seal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_break_goes_after_the_last_and_never_on_page_one() {
        assert_eq!(next_start(&[]), 1);
        assert_eq!(next_start(&[Section::new("a", 4)]), 5);
    }

    #[test]
    fn a_change_touches_only_the_chosen_section() {
        let list = [Section::new("a", 1), Section::new("b", 3)];
        let Edit::SetSections(next) = changed(&list, 1, |s| s.name = "c".into()) else {
            panic!("a section edit");
        };
        assert_eq!(next[0].name, "a");
        assert_eq!(next[1].name, "c");
    }
}

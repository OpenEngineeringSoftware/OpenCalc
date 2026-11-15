//! Why a block has the problems it has, in words. The page marks a block with an outline
//! and says nothing; the Properties panel gives the reasons for the selected block, and
//! the Check window lists them for the whole worksheet.

use opencalc_core::check::{redefinition_message, undefined_message, Finding, Severity};
use opencalc_core::document::{RegionId, RegionKind};
use opencalc_core::eval::Warning;

use super::state::AppState;
use crate::canvas::adapt::rect_of;
use crate::canvas::page_marks::notes;
use crate::sheet::OpenSheet;

/// One thing wrong with a block, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub severity: Severity,
    pub text: String,
}

impl Problem {
    fn warning(text: String) -> Problem {
        Problem {
            severity: Severity::Warning,
            text,
        }
    }
}

/// Everything to say about block `id`, most serious first: an error in what it calculates,
/// a warning about its names, and where it sits on the page.
pub fn of_block(state: &AppState, id: RegionId) -> Vec<Problem> {
    let Some(sheet) = state.active_sheet() else {
        return Vec::new();
    };
    let Some(r) = sheet.doc.region(id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    // The results on show belong to this worksheet only after it has been calculated.
    if state.calc.shown_for == Some(sheet.key) {
        let calculated = match &r.kind {
            RegionKind::Math(m) => !m.source().trim().is_empty(),
            RegionKind::Plot(_) => true,
            _ => false,
        };
        if let (true, Some(Err(e))) = (calculated, state.output.values.get(&id)) {
            out.push(Problem {
                severity: Severity::Error,
                text: e.to_string(),
            });
        }
        for w in &state.output.warnings {
            match w {
                Warning::Redefinition { name, regions } if regions.contains(&id) => {
                    out.push(Problem::warning(redefinition_message(
                        &sheet.doc, name, regions, id,
                    )));
                }
                Warning::UndefinedEvaluation { name, region } if *region == id => {
                    out.push(Problem::warning(undefined_message(name)));
                }
                _ => {}
            }
        }
    }
    out.extend(
        notes(
            &sheet.doc.page(),
            rect_of(r, &sheet.canvas.sizes),
            state.page.1,
        )
        .into_iter()
        .map(Problem::warning),
    );
    out
}

/// The page-position problems of every block, as findings for the Check window. Core's
/// check cannot make these: it does not know how big a block is on the page.
pub fn layout_findings(sheet: &OpenSheet, pages: usize) -> Vec<Finding> {
    let setup = sheet.doc.page();
    sheet
        .doc
        .regions()
        .iter()
        .filter_map(|r| {
            let said = notes(&setup, rect_of(r, &sheet.canvas.sizes), pages);
            if said.is_empty() {
                return None;
            }
            let source = match &r.kind {
                RegionKind::Math(m) => Some(m.source().to_owned()),
                _ => None,
            };
            Some(Finding {
                severity: Severity::Warning,
                region: r.id,
                at: (r.pos.x, r.pos.y),
                label: r.label.clone(),
                message: said.join("; "),
                source,
                range: None,
            })
        })
        .collect()
}

//! Check Worksheet: find what is wrong, list it, and step from problem to problem.
//!
//! The findings come from core's `check`, the same as `opencalc-cli check`, so the
//! window, the keys and the command line agree. They are listed in reading order.

use opencalc_core::check::{check, Finding};

use super::dispatch::Effect;
use super::state::AppState;
use crate::commands::CommandId;

/// What the Check window shows: the findings for one revision of one worksheet.
#[derive(Default)]
pub struct CheckState {
    /// The right panel is on its Problems tab (it also has to be open to be seen).
    pub open: bool,
    /// What is wrong, in reading order: core's findings and the page-position ones.
    pub findings: Vec<Finding>,
    /// Core's findings alone, for the worksheet and revision in `for_sheet`.
    calculated: Vec<Finding>,
    for_sheet: Option<(u32, u64)>,
}

/// Reading order: top to bottom, then left to right.
fn order(a: &Finding, b: &Finding) -> std::cmp::Ordering {
    (a.at.1, a.at.0)
        .partial_cmp(&(b.at.1, b.at.0))
        .unwrap_or(std::cmp::Ordering::Equal)
}

impl AppState {
    /// The Problems tab is showing, so the findings are kept up to date and a hovered row
    /// outlines its block.
    pub fn problems_showing(&self) -> bool {
        self.check.open && self.properties_open && self.active.is_some()
    }

    /// Bring the findings up to date with the active worksheet. Evaluating is done once
    /// for each change; where blocks sit on the page is worked out each time, since the
    /// sizes it needs are measured as the page is drawn.
    pub fn refresh_findings(&mut self) {
        let Some(sheet) = self.active.and_then(|i| self.sheets.get(i)) else {
            self.check.findings.clear();
            self.check.calculated.clear();
            self.check.for_sheet = None;
            return;
        };
        let stamp = (sheet.key, sheet.doc.revision());
        if self.check.for_sheet != Some(stamp) {
            self.check.calculated = check(&sheet.doc);
            self.check.for_sheet = Some(stamp);
        }
        let mut findings = self.check.calculated.clone();
        findings.extend(super::problems::layout_findings(sheet, self.page.1));
        findings.sort_by(order);
        self.check.findings = findings;
    }

    /// Select the region the finding is about and bring it into view.
    fn go_to_finding(&mut self, index: usize) {
        let (Some(f), Some(i)) = (self.check.findings.get(index), self.active) else {
            return;
        };
        let id = f.region;
        let viewport = self.viewport.size();
        let sheet = &mut self.sheets[i];
        sheet.canvas.selection = vec![id];
        sheet.canvas.editing = None;
        sheet.canvas.field = None;
        sheet.reveal(id, viewport);
    }

    /// The next (or previous) finding after the selected region, wrapping round.
    fn step_finding(&mut self, forward: bool) {
        self.refresh_findings();
        let findings = &self.check.findings;
        if findings.is_empty() {
            self.notify("No problems found");
            return;
        }
        let here = self.active_sheet().and_then(|s| {
            let id = *s.canvas.selection.first()?;
            let r = s.doc.region(id)?;
            Some((r.pos.y, r.pos.x))
        });
        let after = |f: &Finding| here.is_none_or(|h| (f.at.1, f.at.0) > h);
        let before = |f: &Finding| here.is_none_or(|h| (f.at.1, f.at.0) < h);
        let index = if forward {
            findings.iter().position(after).unwrap_or(0)
        } else {
            findings
                .iter()
                .rposition(before)
                .unwrap_or(findings.len() - 1)
        };
        self.go_to_finding(index);
    }
}

/// Run a Check command. `None` if `command` is not one of them.
pub fn dispatch_check(state: &mut AppState, command: CommandId) -> Option<Vec<Effect>> {
    match command {
        // Run checks shows the Problems tab of the right panel, opening the panel if need be.
        CommandId::CalcCheck => {
            state.check.open = true;
            state.properties_open = true;
            state.refresh_findings();
        }
        CommandId::CheckClose => state.check.open = false,
        CommandId::WarnNext => state.step_finding(true),
        CommandId::WarnPrev => state.step_finding(false),
        CommandId::GoToFinding(i) => state.go_to_finding(usize::from(i)),
        _ => return None,
    }
    Some(Vec::new())
}

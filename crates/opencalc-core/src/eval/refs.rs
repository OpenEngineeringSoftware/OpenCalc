//! Who reads what: for each region, the regions whose definitions it uses, and the other
//! way round. Used to show where a value comes from and what a change would reach.
//!
//! A name is read from the definition that wins (the last in layout order), exactly as
//! the evaluator does, so what is shown is what is calculated.

use std::collections::HashMap;

use super::plan::Definers;
use crate::document::{PlotInput, RegionId, Worksheet};
use crate::expr::Expr;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct References {
    sources: HashMap<RegionId, Vec<RegionId>>,
    users: HashMap<RegionId, Vec<RegionId>>,
}

impl References {
    /// The regions `id` reads from: those defining the names it uses and the functions it
    /// calls, in layout order. Never `id` itself.
    pub fn sources(&self, id: RegionId) -> &[RegionId] {
        self.sources.get(&id).map_or(&[], Vec::as_slice)
    }

    /// The regions that read from `id`.
    pub fn users(&self, id: RegionId) -> &[RegionId] {
        self.users.get(&id).map_or(&[], Vec::as_slice)
    }
}

/// The references between math regions, and from plots to the regions they read.
pub fn references(regions: &[(RegionId, Expr)], plots: &[(RegionId, PlotInput)]) -> References {
    let definers = Definers::of(regions);
    let (vars, fns) = definers.winners();
    let mut refs = References::default();
    let mut add = |reader: RegionId, exprs: &[&Expr]| {
        let mut found: Vec<RegionId> = Vec::new();
        for e in exprs {
            let reads = e
                .free_names()
                .into_iter()
                .filter_map(|n| vars.get(&n).copied());
            let calls = e
                .called_names()
                .into_iter()
                .filter_map(|n| fns.get(&n).copied());
            for id in reads.chain(calls) {
                if id != reader && !found.contains(&id) {
                    found.push(id);
                }
            }
        }
        for id in &found {
            refs.users.entry(*id).or_default().push(reader);
        }
        if !found.is_empty() {
            refs.sources.insert(reader, found);
        }
    };
    for (id, e) in regions {
        add(*id, &[e]);
    }
    for (id, p) in plots {
        let mut exprs: Vec<&Expr> = vec![&p.x];
        for s in &p.series {
            exprs.push(&s.y);
            exprs.extend(s.x.iter());
        }
        exprs.extend(p.limits.iter().flatten());
        add(*id, &exprs);
    }
    refs
}

impl Worksheet {
    /// Where each region's values come from and who uses them.
    pub fn references(&self) -> References {
        references(&self.math_regions(), &self.plot_inputs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Point, RegionKind};
    use crate::edit::Edit;

    fn sheet(sources: &[&str]) -> (Worksheet, Vec<RegionId>) {
        let mut w = Worksheet::new("t");
        let mut ids = Vec::new();
        for (n, src) in sources.iter().enumerate() {
            let r = w.new_region(RegionKind::math(src), Point::new(0.0, n as f32 * 40.0));
            ids.push(r.id);
            w.apply(Edit::InsertRegions {
                regions: vec![(n, r)],
            })
            .unwrap();
        }
        (w, ids)
    }

    #[test]
    fn a_region_reads_from_the_definitions_of_the_names_it_uses() {
        let (w, id) = sheet(&["F := 10 kN", "A := 2 m^2", "s := F / A", "k := 3"]);
        let r = w.references();
        assert_eq!(r.sources(id[2]), [id[0], id[1]]);
        assert_eq!(r.users(id[0]), [id[2]]);
        assert!(r.sources(id[3]).is_empty() && r.users(id[3]).is_empty());
    }

    #[test]
    fn layout_does_not_matter_and_a_redefinition_is_read_from_the_last() {
        let (w, id) = sheet(&["s := F * 2", "F := 1", "F := 2"]);
        let r = w.references();
        assert_eq!(r.sources(id[0]), [id[2]], "the last definition wins");
        assert!(
            r.users(id[1]).is_empty(),
            "the one that loses is read by no one"
        );
    }

    #[test]
    fn a_function_call_reads_from_the_function_and_a_region_never_from_itself() {
        let (w, id) = sheet(&["f(x) := x + 1", "y := f(2)", "n := n + 1"]);
        let r = w.references();
        assert_eq!(r.sources(id[1]), [id[0]]);
        assert!(r.sources(id[2]).is_empty());
    }

    #[test]
    fn a_plot_reads_from_what_it_plots() {
        let (mut w, id) = sheet(&["F := 10 kN", "w := 1 m"]);
        let spec = crate::document::PlotSpec::default()
            .with_x("w")
            .with_series(0, "F / w");
        let plot = w.new_region(RegionKind::Plot(spec), Point::new(0.0, 100.0));
        let pid = plot.id;
        w.apply(Edit::InsertRegions {
            regions: vec![(2, plot)],
        })
        .unwrap();
        let r = w.references();
        let mut s = r.sources(pid).to_vec();
        s.sort();
        assert_eq!(s, [id[0], id[1]]);
        assert_eq!(r.users(id[0]), [pid]);
    }
}

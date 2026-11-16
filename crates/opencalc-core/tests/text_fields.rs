//! Fields in text (`{name}`): the evaluator says which block defines a name, and the
//! check reports a field that has nothing to show.

use opencalc_core::check::{check, Severity};
use opencalc_core::document::{Point, RegionKind, Worksheet};
use opencalc_core::edit::Edit;
use opencalc_core::eval::evaluate_with;
use opencalc_core::registry::UnitRegistry;

fn sheet(blocks: &[(&str, bool)]) -> Worksheet {
    let mut w = Worksheet::new("t");
    for (n, (src, is_text)) in blocks.iter().enumerate() {
        let kind = if *is_text {
            RegionKind::Text {
                text: (*src).into(),
            }
        } else {
            RegionKind::math(src)
        };
        let r = w.new_region(kind, Point::new(0.0, 40.0 * n as f32));
        w.apply(Edit::InsertRegions {
            regions: vec![(n, r)],
        })
        .unwrap();
    }
    w
}

#[test]
fn the_output_says_which_block_defines_each_variable() {
    let w = sheet(&[
        ("a := 1", false),
        ("a := 2", false),
        ("b := a + 1", false),
        ("a =", false),
    ]);
    let out = evaluate_with(&w.math_regions(), &UnitRegistry::builtin());
    let ids: Vec<_> = w.regions().iter().map(|r| r.id).collect();
    assert_eq!(out.defined["a"], ids[1], "the last definition wins");
    assert_eq!(out.defined["b"], ids[2]);
    assert_eq!(out.defined.len(), 2, "an evaluation defines nothing");
}

#[test]
fn a_field_with_a_value_is_fine_and_the_others_are_warnings() {
    let w = sheet(&[
        ("a := 3 m", false),
        ("bad := missing_name + 1", false),
        ("Width {a} and {a:2,mm}; {nothing}; {bad}", true),
    ]);
    let found: Vec<_> = check(&w)
        .into_iter()
        .filter(|f| f.severity == Severity::Warning)
        .collect();
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].message.contains("'nothing'"));
    assert_eq!(found[0].range, Some((24, 33)));
    assert!(found[1].message.contains("has an error"));
}

#[test]
fn braces_that_are_not_fields_are_not_reported() {
    let w = sheet(&[("Set {1, 2} and { open", true)]);
    assert!(check(&w).is_empty());
}

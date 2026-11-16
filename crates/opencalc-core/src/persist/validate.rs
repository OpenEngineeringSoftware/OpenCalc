//! Checks on a loaded worksheet beyond "it parses". A file is untrusted input:
//! what can be repaired safely is repaired and reported, anything else refuses the
//! file with a reason. The same checks run before saving, so the app can never
//! write a file it would not load.

use crate::document::{MAX_PICTURES, MAX_PICTURE_BYTES};
use std::collections::HashSet;
use std::fmt;

use super::LoadError;
use crate::document::{
    Master, MathRegion, PlotSpec, Point, Region, RegionId, RegionKind, Size, Worksheet, MAX_SERIES,
    PALETTE_SIZE,
};

use crate::document::MAX_MASTERS;

pub const MAX_REGIONS: usize = 50_000;
pub const MAX_CUSTOM_UNITS: usize = 1_000;
/// Longest text accepted in any one field, in characters.
pub const MAX_TEXT_CHARS: usize = 65_536;
/// Positions are kept within this distance of the origin.
pub const MAX_COORD: f32 = 1.0e6;
/// Sizes are kept at or below this.
pub const MAX_EXTENT: f32 = 1.0e5;

/// Something wrong in a file that was fixed on loading.
#[derive(Clone, Debug, PartialEq)]
pub enum Repair {
    /// The next free region number was not above the highest one in use.
    NextIdRaised { from: u64, to: u64 },
    /// A region's position was not a usable number, or was far off the page.
    PositionFixed(RegionId),
    /// A region's size was not usable.
    SizeFixed(RegionId),
    /// A plot had no data series; a blank one was added to type into.
    SeriesAdded(RegionId),
    /// The page margin was out of range.
    MarginFixed,
    /// A plot had more series styles than series, or a colour outside the palette.
    StylesFixed(RegionId),
    /// A text region had styling that did not fit its text; it was trimmed.
    RunsFixed(RegionId),
    /// A table had a ragged shape or too many cells; it was trimmed to fit.
    TableFixed(RegionId),
    /// A shape had a number out of range or a colour that is not in the palette.
    ShapeFixed(RegionId),
    /// A data box had a name it cannot have or a label that was too long or too wide.
    DataBoxFixed(RegionId),
    /// A page named a master the file does not have; it uses none.
    PageMasterDropped(usize),
}

impl fmt::Display for Repair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Repair::NextIdRaised { from, to } => {
                write!(f, "the next region number was {from}, raised to {to}")
            }
            Repair::PositionFixed(id) => write!(f, "region {} had an unusable position", id.0),
            Repair::SizeFixed(id) => write!(f, "region {} had an unusable size", id.0),
            Repair::SeriesAdded(id) => write!(f, "plot {} had no series; one was added", id.0),
            Repair::MarginFixed => write!(f, "the page margin was out of range"),
            Repair::StylesFixed(id) => write!(f, "plot {} had unusable series styles", id.0),
            Repair::RunsFixed(id) => write!(f, "text region {} had styling that did not fit", id.0),
            Repair::TableFixed(id) => write!(f, "table {} had an unusable shape", id.0),
            Repair::ShapeFixed(id) => write!(f, "shape {} had a setting out of range", id.0),
            Repair::DataBoxFixed(id) => write!(f, "data box {} had a setting out of range", id.0),
            Repair::PageMasterDropped(page) => {
                write!(f, "page {} named a master that does not exist", page + 1)
            }
        }
    }
}

fn too_long(what: &'static str, text: &str) -> Result<(), LoadError> {
    // Bytes are at least chars, so a short byte length rules the long case out cheaply.
    if text.len() > MAX_TEXT_CHARS && text.chars().count() > MAX_TEXT_CHARS {
        return Err(LoadError::TooLong {
            what,
            limit: MAX_TEXT_CHARS,
        });
    }
    Ok(())
}

fn math(what: &'static str, m: &MathRegion) -> Result<(), LoadError> {
    too_long(what, m.source())
}

fn check_text(r: &Region) -> Result<(), LoadError> {
    too_long("a region label", &r.label)?;
    match &r.kind {
        RegionKind::Math(m) => math("a math source", m),
        RegionKind::Text { text } => too_long("a text region", text),
        RegionKind::Area { title } => too_long("an area title", title),
        RegionKind::Plot(p) => {
            too_long("a plot title", &p.title)?;
            too_long("a plot axis label", &p.x_label)?;
            too_long("a plot axis label", &p.y_label)?;
            math("a plot source", &p.x)?;
            p.series.iter().try_for_each(|s| math("a plot source", s))
        }
        RegionKind::Table(t) => t
            .rows
            .iter()
            .flatten()
            .chain(t.columns.iter().flat_map(|c| [&c.header, &c.unit]))
            .try_for_each(|s| too_long("a table cell", s)),
        RegionKind::Shape(_) => Ok(()),
        RegionKind::DataBox(d) => too_long("a data box label", &d.label),
        RegionKind::Picture(p) => {
            too_long("a picture name", &p.name)?;
            too_long("a picture description", &p.alt)?;
            if p.png().len() > MAX_PICTURE_BYTES {
                return Err(LoadError::TooLong {
                    what: "a picture (bytes)",
                    limit: MAX_PICTURE_BYTES,
                });
            }
            Ok(())
        }
    }
}

fn fix_geometry(r: &mut Region) -> Vec<Repair> {
    let mut out = Vec::new();
    let coord = |v: f32| {
        if v.is_finite() {
            v.clamp(-MAX_COORD, MAX_COORD)
        } else {
            0.0
        }
    };
    let pos = Point::new(coord(r.pos.x), coord(r.pos.y));
    if pos != r.pos {
        r.pos = pos;
        out.push(Repair::PositionFixed(r.id));
    }
    let usable = |v: f32| v.is_finite() && v > 0.0;
    let size = if usable(r.size.w) && usable(r.size.h) {
        Size::new(r.size.w.min(MAX_EXTENT), r.size.h.min(MAX_EXTENT))
    } else {
        r.kind.default_size()
    };
    if size != r.size {
        r.size = size;
        out.push(Repair::SizeFixed(r.id));
    }
    out
}

fn check_plot(id: RegionId, p: &mut PlotSpec) -> Result<Option<Repair>, LoadError> {
    if p.series.len() > MAX_SERIES {
        return Err(LoadError::TooMany {
            what: "series in a plot",
            limit: MAX_SERIES,
        });
    }
    for s in &p.styles {
        too_long("a series name", &s.name)?;
        too_long("a series' x values", &s.x)?;
    }
    too_long("a plot axis caption", &p.options.y2_label)?;
    for limit in p.options.limits() {
        too_long("a plot axis limit", limit.source())?;
    }
    let mut repaired = false;
    if p.styles.len() > p.series.len() {
        p.styles.truncate(p.series.len());
        repaired = true;
    }
    for s in &mut p.styles {
        if s.colour.is_some_and(|c| c >= PALETTE_SIZE) {
            s.colour = None;
            repaired = true;
        }
    }
    if p.series.is_empty() {
        p.series.push(MathRegion::new(""));
        return Ok(Some(Repair::SeriesAdded(id)));
    }
    Ok(repaired.then_some(Repair::StylesFixed(id)))
}

/// What can be repaired in one block, whether it is on a page or on a master.
fn repair_region(r: &mut Region, repairs: &mut Vec<Repair>) -> Result<(), LoadError> {
    repairs.extend(fix_geometry(r));
    let id = r.id;
    if let RegionKind::Plot(p) = &mut r.kind {
        repairs.extend(check_plot(id, p)?);
    }
    if let RegionKind::Text { text } = &r.kind {
        let fitted = crate::document::normalise_runs(&r.runs, text.chars().count());
        if fitted != r.runs {
            r.runs = fitted;
            repairs.push(Repair::RunsFixed(id));
        }
    }
    if let RegionKind::DataBox(d) = &mut r.kind {
        if !d.is_valid() {
            **d = std::mem::take(&mut **d).repaired();
            repairs.push(Repair::DataBoxFixed(r.id));
        }
    }
    if let RegionKind::Shape(s) = &mut r.kind {
        if !s.is_valid() {
            **s = std::mem::take(&mut **s).repaired();
            repairs.push(Repair::ShapeFixed(id));
        }
    }
    if let RegionKind::Table(t) = &mut r.kind {
        if !t.is_valid() {
            **t = std::mem::take(&mut **t).repaired();
            repairs.push(Repair::TableFixed(id));
        }
    }
    Ok(())
}

/// A page that names a master the file lacks uses none.
fn drop_unknown_page_masters(ws: &mut Worksheet, repairs: &mut Vec<Repair>) {
    let known: Vec<_> = ws.masters.iter().map(|m| m.id).collect();
    for (page, choice) in ws.page_masters.iter_mut().enumerate() {
        if choice.is_some_and(|id| !known.contains(&id)) {
            *choice = None;
            repairs.push(Repair::PageMasterDropped(page));
        }
    }
    ws.page_masters = crate::document::normalise_choices(std::mem::take(&mut ws.page_masters));
}

/// Check `ws`, repairing what can be repaired. Returns the repairs made.
pub fn check(ws: &mut Worksheet) -> Result<Vec<Repair>, LoadError> {
    if ws.regions.len() > MAX_REGIONS {
        return Err(LoadError::TooMany {
            what: "regions",
            limit: MAX_REGIONS,
        });
    }
    if ws.custom_units.len() > MAX_CUSTOM_UNITS {
        return Err(LoadError::TooMany {
            what: "custom units",
            limit: MAX_CUSTOM_UNITS,
        });
    }
    let pictures = ws
        .regions
        .iter()
        .filter(|r| matches!(&r.kind, RegionKind::Picture(p) if !p.is_empty()))
        .count();
    if pictures > MAX_PICTURES {
        return Err(LoadError::TooMany {
            what: "pictures",
            limit: MAX_PICTURES,
        });
    }
    too_long("the title", &ws.title)?;
    ws.pages = ws.pages();
    if ws.masters.len() > MAX_MASTERS {
        return Err(LoadError::TooMany {
            what: "masters",
            limit: MAX_MASTERS,
        });
    }
    if let Some(why) = crate::document::property_problem(&ws.properties) {
        return Err(LoadError::BadWorksheet(format!("document data: {why}")));
    }
    for p in &ws.properties {
        too_long("a piece of document data", &p.value)?;
    }
    let mut master_ids = HashSet::new();
    for m in &ws.masters {
        too_long("a master name", &m.name)?;
        if !master_ids.insert(m.id) {
            return Err(LoadError::BadWorksheet(format!(
                "two masters have the number {}",
                m.id.0
            )));
        }
        if let Some(r) = m.regions.iter().find(|r| !Master::allows(&r.kind)) {
            return Err(LoadError::BadWorksheet(format!(
                "block {} is on a master but is not text, a shape or a picture",
                r.id.0
            )));
        }
    }
    let mut ids = HashSet::with_capacity(ws.regions.len());
    let mut highest = 0;
    for r in ws
        .regions
        .iter()
        .chain(ws.masters.iter().flat_map(|m| &m.regions))
    {
        if !ids.insert(r.id) {
            return Err(LoadError::DuplicateId(r.id));
        }
        highest = highest.max(r.id.0);
        check_text(r)?;
    }
    let mut repairs = Vec::new();
    let needed = highest.checked_add(1).ok_or(LoadError::IdOverflow)?;
    if ws.next_id < needed {
        repairs.push(Repair::NextIdRaised {
            from: ws.next_id,
            to: needed,
        });
        ws.next_id = needed;
    }
    ws.units().map_err(LoadError::Units)?;
    let page = ws.page.sanitised();
    if page != ws.page {
        ws.page = page;
        repairs.push(Repair::MarginFixed);
    }
    for r in ws
        .regions
        .iter_mut()
        .chain(ws.masters.iter_mut().flat_map(|m| m.regions.iter_mut()))
    {
        repair_region(r, &mut repairs)?;
    }
    drop_unknown_page_masters(ws, &mut repairs);
    Ok(repairs)
}

#[cfg(test)]
mod master_tests {
    use super::*;

    fn sheet(json: &str) -> Worksheet {
        serde_json::from_str(json).expect("a worksheet")
    }

    const TEXT: &str =
        r#"{"id":5,"pos":{"x":0,"y":0},"size":{"w":50,"h":20},"kind":{"Text":{"text":"{page}"}}}"#;

    #[test]
    fn a_page_naming_a_master_the_file_lacks_uses_none_and_the_number_stays_ahead() {
        let mut w = sheet(&format!(
            r#"{{"title":"t","regions":[],"next_id":1,
                "masters":[{{"id":1,"name":"A","regions":[{TEXT}]}}],
                "page_masters":[1,7,null,7]}}"#
        ));
        let repairs = check(&mut w).unwrap();
        assert!(repairs.contains(&Repair::PageMasterDropped(1)));
        assert!(repairs.contains(&Repair::PageMasterDropped(3)));
        assert_eq!(
            w.page_masters().len(),
            2,
            "the first page uses A and the ones after it none, said once"
        );
        assert!(w.next_id > 5, "a block on a master counts when numbering");
    }

    #[test]
    fn a_calculation_on_a_master_or_a_repeated_number_refuses_the_file() {
        let math = r#"{"id":5,"pos":{"x":0,"y":0},"size":{"w":50,"h":20},"kind":{"Math":{"source":"a := 1"}}}"#;
        let mut w = sheet(&format!(
            r#"{{"title":"t","regions":[],"next_id":9,"masters":[{{"id":1,"name":"A","regions":[{math}]}}]}}"#
        ));
        assert!(matches!(check(&mut w), Err(LoadError::BadWorksheet(_))));
        let mut w = sheet(&format!(
            r#"{{"title":"t","regions":[],"next_id":9,
                "masters":[{{"id":1,"name":"A","regions":[{TEXT}]}},{{"id":2,"name":"B","regions":[{TEXT}]}}]}}"#
        ));
        assert!(matches!(check(&mut w), Err(LoadError::DuplicateId(_))));
        let mut w = sheet(
            r#"{"title":"t","regions":[],"next_id":9,"masters":[{"id":1,"name":"A"},{"id":1,"name":"B"}]}"#,
        );
        assert!(matches!(check(&mut w), Err(LoadError::BadWorksheet(_))));
    }
}

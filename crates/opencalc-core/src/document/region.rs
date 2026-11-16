//! Regions: the things placed on a worksheet.

use serde::{Deserialize, Serialize};

use super::geometry::{Point, Size};
use super::picture::PictureSpec;
use super::plot::PlotSpec;
use super::result_format::ResultFormat;
use super::shape::{ShapeKind, ShapeSpec};
use super::table::TableSpec;
use crate::expr::Expr;
use crate::parser::parse;

/// Stable identity of a region within one worksheet. Never a list position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RegionId(pub u64);

/// A Math region: typed source text and the expression parsed from it.
///
/// The **source text is canonical** (decision D5 in `docs/ARCHITECTURE.md`): it is
/// what is saved, and the expression is always derived from it. The two fields are
/// private and change together, so they can never disagree. This keeps the file
/// format independent of the AST until the structured math editor exists.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "MathSource", into = "MathSource")]
pub struct MathRegion {
    source: String,
    expr: Expr,
    format: ResultFormat,
}

/// The saved form of a [`MathRegion`]: the source text only.
#[derive(Serialize, Deserialize)]
struct MathSource {
    source: String,
    #[serde(default, skip_serializing_if = "ResultFormat::is_default")]
    format: ResultFormat,
}

impl From<MathSource> for MathRegion {
    fn from(s: MathSource) -> MathRegion {
        let mut m = MathRegion::new(&s.source);
        m.format = s.format;
        m
    }
}

impl From<MathRegion> for MathSource {
    fn from(m: MathRegion) -> MathSource {
        MathSource {
            source: m.source,
            format: m.format,
        }
    }
}

impl MathRegion {
    /// Parse `source`. Never fails: a parse error becomes `Expr::Error`.
    pub fn new(source: &str) -> MathRegion {
        MathRegion {
            source: source.to_owned(),
            expr: parse(source),
            format: ResultFormat::default(),
        }
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn expr(&self) -> &Expr {
        &self.expr
    }

    /// How the result is shown.
    pub fn format(&self) -> ResultFormat {
        self.format.clone()
    }

    pub(crate) fn set_format(&mut self, format: ResultFormat) {
        self.format = format;
    }

    pub(crate) fn set_source(&mut self, source: String) {
        self.expr = parse(&source);
        self.source = source;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RegionKind {
    Math(MathRegion),
    Text {
        text: String,
    },
    Area {
        title: String,
    },
    Plot(PlotSpec),
    /// Boxed, like a plot's options, to keep every region small.
    Table(Box<TableSpec>),
    /// Boxed for the same reason as the table.
    Picture(Box<PictureSpec>),
    /// A drawn shape. Boxed like the others.
    Shape(Box<ShapeSpec>),
    /// A box that shows and edits one piece of the document data.
    DataBox(Box<super::DataBoxSpec>),
}

impl RegionKind {
    pub fn math(source: &str) -> RegionKind {
        RegionKind::Math(MathRegion::new(source))
    }

    /// An empty X-Y plot.
    pub fn plot() -> RegionKind {
        RegionKind::Plot(PlotSpec::default())
    }

    /// A picture with no image yet.
    pub fn picture() -> RegionKind {
        RegionKind::Picture(Box::default())
    }

    /// A shape of `kind` with the usual colours.
    pub fn shape(kind: ShapeKind) -> RegionKind {
        RegionKind::Shape(Box::new(ShapeSpec::of(kind)))
    }

    /// A data box for the document data called `name`.
    pub fn data_box(name: &str) -> RegionKind {
        RegionKind::DataBox(Box::new(super::DataBoxSpec::for_name(name)))
    }

    /// A blank table.
    pub fn table() -> RegionKind {
        RegionKind::Table(Box::default())
    }

    /// Short name of the region type, for display and diagnostics.
    pub fn label(&self) -> &'static str {
        match self {
            RegionKind::Math(_) => "Math",
            RegionKind::Text { .. } => "Text",
            RegionKind::Area { .. } => "Area",
            RegionKind::Plot(_) => "Plot",
            RegionKind::Table(_) => "Table",
            RegionKind::Picture(_) => "Picture",
            RegionKind::Shape(s) => s.kind.label(),
            RegionKind::DataBox(_) => "Data box",
        }
    }

    /// Starting size in document units.
    pub fn default_size(&self) -> Size {
        match self {
            RegionKind::Math(_) => Size::new(160.0, 32.0),
            RegionKind::Text { .. } => Size::new(240.0, 40.0),
            RegionKind::Area { .. } => Size::new(320.0, 200.0),
            RegionKind::Plot(_) | RegionKind::Table(_) | RegionKind::Picture(_) => {
                Size::new(260.0, 170.0)
            }
            RegionKind::Shape(_) => Size::new(160.0, 100.0),
            RegionKind::DataBox(_) => Size::new(300.0, 30.0),
        }
    }

    /// Whether the region's content size comes from typesetting rather than the
    /// stored size. For these the stored size is only a starting guess, and the UI
    /// measures the real size (it is UI state, not document content).
    pub fn is_auto_sized(&self) -> bool {
        matches!(
            self,
            RegionKind::Math(_)
                | RegionKind::Text { .. }
                | RegionKind::Table(_)
                | RegionKind::DataBox(_)
        )
    }

    /// Whether the content can be edited in place.
    pub fn is_editable(&self) -> bool {
        matches!(
            self,
            RegionKind::Math(_) | RegionKind::Text { .. } | RegionKind::DataBox(_)
        )
    }
}

/// Where the lines of a text region sit between its left and right edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlign {
    #[default]
    Left,
    Centre,
    Right,
}

impl TextAlign {
    pub const ALL: [TextAlign; 3] = [TextAlign::Left, TextAlign::Centre, TextAlign::Right];

    pub fn label(self) -> &'static str {
        match self {
            TextAlign::Left => "Left",
            TextAlign::Centre => "Centre",
            TextAlign::Right => "Right",
        }
    }
}

/// What happens to text that is too long for a block that does not wrap it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextOverflow {
    /// The text stops at the edge of the block.
    #[default]
    Cut,
    /// The text stops short of the edge and ends in an ellipsis (the three dots).
    Ellipsis,
    /// The text is made smaller until the line fits, down to half its size; a line that is
    /// still too long then ends in an ellipsis.
    Shrink,
}

impl TextOverflow {
    pub const ALL: [TextOverflow; 3] = [
        TextOverflow::Cut,
        TextOverflow::Ellipsis,
        TextOverflow::Shrink,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TextOverflow::Cut => "Cut off",
            TextOverflow::Ellipsis => "Ellipsis",
            TextOverflow::Shrink => "Shrink to fit",
        }
    }
}

/// How the text of a text block (or a data box) looks as a whole: bold and italic, where its
/// lines sit, and whether it wraps. Text that does not wrap is one line, cut at the block's
/// edge or ended with an ellipsis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontStyle {
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_left")]
    pub align: TextAlign,
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub wrap: bool,
    #[serde(default, skip_serializing_if = "is_cut")]
    pub overflow: TextOverflow,
}

impl Default for FontStyle {
    fn default() -> FontStyle {
        FontStyle {
            bold: false,
            italic: false,
            align: TextAlign::Left,
            wrap: true,
            overflow: TextOverflow::Cut,
        }
    }
}

fn yes() -> bool {
    true
}

fn is_true(b: &bool) -> bool {
    *b
}

fn is_left(align: &TextAlign) -> bool {
    *align == TextAlign::Left
}

fn is_cut(overflow: &TextOverflow) -> bool {
    *overflow == TextOverflow::Cut
}

impl FontStyle {
    pub fn is_default(&self) -> bool {
        *self == FontStyle::default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Region {
    pub id: RegionId,
    /// Top-left corner in document space.
    pub pos: Point,
    pub size: Size,
    pub kind: RegionKind,
    /// Bold and italic. Only a text region uses them; others keep the default.
    #[serde(default, skip_serializing_if = "FontStyle::is_default")]
    pub style: FontStyle,
    /// A locked region cannot be moved, resized, edited, restyled or deleted until
    /// it is unlocked. Core refuses such edits, so no part of the program can
    /// change one by mistake.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    /// Draw a line round the region (on the page and in exports).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub border: bool,
    /// A colour behind a text region's text (a banner, a heading bar). None: the page shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<super::Colour>,
    /// Styled stretches of a text region (see `rich`); empty for plain text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<super::rich::Run>,
    /// A short name for finding the region again (empty: none). Shown beside the
    /// region while editing, never on the printed page.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Draw order: a higher number is painted later, so lies on top. Equal numbers
    /// keep list order. Never affects calculation (see `order`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub z: i32,
}

/// The longest a block's summary is, in characters.
const SUMMARY_CHARS: usize = 24;

impl Region {
    /// A few words that name the block: its label, else the start of what it holds.
    pub fn summary(&self) -> String {
        let said = if self.label.trim().is_empty() {
            match &self.kind {
                RegionKind::Math(m) => m.source().lines().next().unwrap_or("").to_owned(),
                RegionKind::Text { text } => text.lines().next().unwrap_or("").to_owned(),
                RegionKind::Area { title } => title.clone(),
                other => other.label().to_owned(),
            }
        } else {
            self.label.clone()
        };
        let said = said.trim();
        if said.chars().count() > SUMMARY_CHARS {
            let cut: String = said.chars().take(SUMMARY_CHARS - 1).collect();
            format!("{cut}\u{2026}")
        } else {
            said.to_owned()
        }
    }
}

fn is_zero(z: &i32) -> bool {
    *z == 0
}

/// Longest label the program sets, in characters.
pub const MAX_LABEL_CHARS: usize = 60;

/// A label as it will be kept: control characters and surrounding blanks removed,
/// cut to [`MAX_LABEL_CHARS`].
pub fn clean_label(raw: &str) -> String {
    let flat: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    flat.trim().chars().take(MAX_LABEL_CHARS).collect()
}

#[cfg(test)]
mod label_tests {
    use super::*;

    #[test]
    fn a_label_is_one_line_trimmed_and_cut_to_length() {
        assert_eq!(clean_label("  Beam check  "), "Beam check");
        assert_eq!(clean_label("a\nb\tc"), "a b c");
        assert_eq!(clean_label("   "), "");
        let long = "x".repeat(MAX_LABEL_CHARS + 20);
        assert_eq!(clean_label(&long).chars().count(), MAX_LABEL_CHARS);
        assert_eq!(clean_label("\u{3c0} r\u{b2}"), "\u{3c0} r\u{b2}");
    }
}

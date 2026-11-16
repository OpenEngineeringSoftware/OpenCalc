//! How the text of a block looks as a whole: alignment, wrap, what happens to a line that is too
//! long, and where the text sits in a block of a set height.

use serde::{Deserialize, Serialize};

/// A text block's stored height at or below this means "as tall as its text". Above it, the
/// block is at least that tall (a band or a box of a set height).
pub const AUTO_HEIGHT: f32 = 1.0;

/// Where the text of a block of a set height sits between its top and bottom edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerticalAlign {
    #[default]
    Top,
    Middle,
    Bottom,
}

impl VerticalAlign {
    /// How much of the spare room in a block goes above the text: none, half or all of it.
    pub fn share(self) -> f32 {
        match self {
            VerticalAlign::Top => 0.0,
            VerticalAlign::Middle => 0.5,
            VerticalAlign::Bottom => 1.0,
        }
    }

    pub const ALL: [VerticalAlign; 3] = [
        VerticalAlign::Top,
        VerticalAlign::Middle,
        VerticalAlign::Bottom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            VerticalAlign::Top => "Top",
            VerticalAlign::Middle => "Middle",
            VerticalAlign::Bottom => "Bottom",
        }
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
    #[serde(default, skip_serializing_if = "is_top")]
    pub valign: VerticalAlign,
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
            valign: VerticalAlign::Top,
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

fn is_top(v: &VerticalAlign) -> bool {
    *v == VerticalAlign::Top
}

fn is_cut(overflow: &TextOverflow) -> bool {
    *overflow == TextOverflow::Cut
}

impl FontStyle {
    pub fn is_default(&self) -> bool {
        *self == FontStyle::default()
    }
}

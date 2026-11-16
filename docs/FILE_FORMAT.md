# The OpenCalc file format (`.ocalc`), version 3

This describes what is in a worksheet file, so other tools can read or write one.
The code that does it is `opencalc-core/src/persist*`. The examples below are
loaded by a test (`tests/file_format_doc.rs`), so they cannot drift from the code.

## 1. The container

A `.ocalc` file is an ordinary ZIP archive (deflate) with these entries:

| Entry | Content |
|---|---|
| `manifest.json` | Format version and the program that wrote the file. At most 64 KB. |
| `worksheet.json` | The worksheet. UTF-8 JSON. At most 64 MB. |

Other entries are ignored, so later versions can add parts (pictures and data
snapshots will live under `assets/`). Entry names must not be absolute, contain
`..` or backslashes, or repeat. An archive may hold at most 8 entries. Unzip it with
any tool to read it; nothing is encrypted or compressed in a special way.

Files written by OpenCalc are deterministic: the same worksheet gives the same
bytes (fixed entry order and times, pretty-printed JSON), so they diff cleanly and
suit version control. A reader must not rely on that.

## 2. The manifest

```json manifest
{"format_version":3,"app":"opencalc 0.0.1"}
```

- `format_version` (whole number, at least 1) is the version of `worksheet.json`.
  A reader that only understands versions up to N must refuse a file with a larger
  number rather than guess at it.
- `app` names the program that wrote the file. Informational.
- `kind` is `"template"` for a template (extension `.ocalct`) and absent for a worksheet.
  A template is otherwise an ordinary worksheet file. File > New from template makes
  an untitled copy; opening the template itself edits it and saves it back as a template.

## 3. The worksheet

```json worksheet
{
  "title": "Axial stress",
  "regions": [
    {
      "id": 1,
      "pos": { "x": 40.0, "y": 20.0 },
      "size": { "w": 160.0, "h": 32.0 },
      "kind": { "Math": { "source": "F := 10 kN" } }
    },
    {
      "id": 2,
      "pos": { "x": 40.0, "y": 60.0 },
      "size": { "w": 240.0, "h": 40.0 },
      "kind": { "Text": { "text": "The load on the bar" } }
    }
  ],
  "next_id": 3
}
```

| Field | Meaning |
|---|---|
| `title` | The worksheet's name. |
| `regions` | The things on the page, **back to front**. This order is also creation order, and it decides which of several definitions of one name wins (the last). |
| `next_id` | The next region number to hand out. Numbers are never reused. Must be above every `id`; a reader repairs it if not. |
| `unit_system` | `"Si"` (default), `"Uscs"` or `"Cgs"`. Which units results are shown in. Display only: values are always computed in SI. |
| `custom_units` | Units the worksheet defines (default none). See section 5. |
| `page` | Paper, orientation and margin (default A4, portrait, 20 mm). See section 6. |
| `pages` | The least number of pages (default 1; omitted when 1). See section 6b. |
| `results` | How results are shown unless a math region says otherwise: `{ "notation": "scientific", "decimals": 2 }`, either part may be omitted (plain numbers, up to three decimals). Omitted when nothing is set. Display only. |

A region has an `id` (unique whole number), a `pos` (top-left corner) and a `size`,
both in **document units of 1/96 inch**, and a `kind`. A text region may also have
a `style`, `{ "bold": true, "italic": false, "align": "Centre" }` (bold and italic default to false
and `align` to `"Left"`, the others being `"Centre"` and `"Right"`; omitted when plain). `"wrap": false`
makes the text one line that stops at the block's edge, and `"overflow": "Ellipsis"` ends such a line with an
ellipsis instead of cutting it, and `"overflow": "Shrink"` makes the text smaller until the line fits, down to half its size,
then ends it with an ellipsis (the default is `"Cut"`); both are left out when they are the defaults. Any region may be `"locked": true` (default false, omitted when
unlocked): it cannot be moved, edited or deleted until unlocked. Any region may
have `"border": true` (default false, omitted when off): a thin line is drawn round
it on the page and in exports. A text region may have a `"fill"` (a colour as in
section 3e; omitted when none): a block of colour behind the text, as wide as the region and as
tall as its text (or as tall as the block's set height, below), for a banner or a heading bar.
A text region's (or data box's) `size.h` of 1 or less means it is as tall as its text; more than that is a set height, and the block
is at least that tall (taller if its text needs it). `"valign"` in the `style` (`"Top"` default, `"Middle"`,
`"Bottom"`; omitted at the default) says where the text sits in a block taller than it needs. Any region may
also have a `"label"`, a short name to find it by (the program sets at most 60
characters; omitted when empty):

| `kind` | JSON | Notes |
|---|---|---|
| Math | `{ "Math": { "source": "…", "format": { "notation": "scientific", "decimals": 4, "unit": "mm" } } }` | The expression, as text. `format` is how the result is shown and may be omitted: `notation` is `"general"`, `"scientific"` or `"engineering"`, or omitted to take the worksheet's `results`; `decimals` is 0 to 15, or omitted to take the worksheet's (up to three, with trailing zeros dropped, when it sets none). `unit` is `"m"`, `"mm"`, `"in"`, `"N"` or `"kN"`: show the result in that unit when it is a length or a force of the same kind, otherwise ignored; `custom` is any unit expression typed for the region (`"bar"`, `"kJ/kg"`) and wins over `unit`. Display only. A count above 15 is read as 15. |
| Text | `{ "Text": { "text": "…" } }` | Styled stretches are saved beside it on the region as `runs`; see section 3d. |
| Area | `{ "Area": { "title": "…" } }` | A titled box. |
| Plot | `{ "Plot": { "title": "", "x_label": "", "y_label": "", "x": { "source": "…" }, "series": [ { "source": "…" } ], "options": { … }, "styles": [ { … } ] } }` | At most 8 series, at least 1. Titles, labels, `options` and `styles` may be omitted; see section 3a. |
| Table | `{ "Table": { "name": "loads", "columns": [ { "header": "x", "unit": "m" }, { "unit": "kN" } ], "rows": [ [ "1", "10" ], [ "2", "20" ] ] } }` | A grid of numbers that defines `name` as a matrix. Cells are the text typed; a column has one unit (blank for none). At least one row and column, at most 64 columns and 4096 cells; a file outside that is trimmed on opening. See section 3b. |
| DataBox | `{ "DataBox": { "name": "rev", "label": "Revision", "label_width": 110.0 } }` | A box that shows and edits one piece of document data (6d), with a label beside it; see section 3f. |
| Picture | `{ "Picture": { "name": "beam.png", "alt": "…", "data": "<base64>" } }` | A PNG image kept inside the worksheet. `data` is the PNG file as base64 text (empty: no image yet); `name` is a label only. At most 2 MB per image, 8192 pixels on a side and 16 million pixels, and 16 pictures per worksheet. See section 3c. |

**Math is saved as the text typed, not as a parsed tree.** The program parses it
again on opening. This keeps the file independent of the program's internals: a
source that this version cannot read opens as an error in that region, and is
never lost.

Unknown fields are ignored on reading. A reader that writes a file back out should
keep what it does not understand where it can, but is not required to.

### 3b. Tables (version 2)

A table is evaluated as `name := [row; row; ...]`, each cell followed by its column's
unit, so it can be used by name like any other definition and its units are checked.
A table with no name, or with every cell blank, defines nothing. A blank or
non-number cell makes the table an error that names the row and column.

Files from before tables had content hold the bare string `"Table"` as the kind.
The reader turns that into an empty 3 by 2 table.

### 3f. Data boxes

A data box is a block of its own kind (not a text block) that shows the document data (6d) called
`name` in a bordered box, with `label` in a column `label_width` document units wide beside it
(blank label: none; `label_width` 0 to 600, default 110). Typing in the box changes that piece of data, and
makes it if there is none of that name, so everything that shows `{name}` follows. A blank `name`
means the box is not connected to anything (`check` warns). A name that cannot be document data
(`page`, `pages`, `title`, or not letters, digits and underscores) is blanked when a file is opened.
It takes the block's `style` (bold, italic, `align`, `wrap`, `overflow`) for its value, may be on a page or
on a master, and is as wide as its region and as tall as its text. In Draft view the box is tinted so
it is plain which boxes write to the data; a print draws the box without the tint.

### 3d-1. Fields in text

A field is not stored as a separate thing: it is the characters `{name}` in the text of a
text region, so a file holds exactly what was typed. When the region is drawn or printed,
`{name}` shows the current value of the variable `name`, the one a `name := ...` block
defines (the last such block wins, as everywhere). `{name:2}` sets the decimals, `{name:kW}`
the unit, `{name:2,kW}` both; the value is otherwise shown as a result is, with the
worksheet's `results` setting. A brace that does not make a field (`{}`, `{1, 2}`, a lone `{`)
stays as typed, and a field that cannot be shown (no such name, or its block has an error)
stays as typed too and is reported as a warning by `check`. A value that is text (`rev := "P01"`) shows as the text itself, without its quotes. A text block with a field in it is only text: typing in it changes the block's text, never the data (a data box, 3f, is the block that edits the data). A unit a worksheet defines (`scmh`) may be named in a field's format as well as a built-in one. Styled stretches (`runs`) that
cover a field cover its value. While the text is being edited the fields show as typed.
Document data (`properties`, 6d) is read the same way. Three names need no definition: `{page}` (the page the text is on; for a block on a master, the page being drawn), `{pages}` (how many pages there are) and `{title}`; they win over a variable of the same name. Draft view tints a value (and an undefined name in amber); a print has no tint.

### 3d. Rich text (version 2)

A text region may have `runs` on the region itself (beside `kind`, like `style`):
a list of `{ "len": 5, "bold": true, "italic": false, "underline": false, "colour": {"Theme": {"slot": 4, "shade": 0}} }`
(every field but `len` optional and omitted when off). Runs follow one another from
the first character; `len` counts characters; characters after the last run are
plain. `colour` is a colour as in section 3e (a palette place with a shade, or an exact colour; `"Auto"` and a
place that is not there are dropped, which is the normal text colour) and `size` is a size in points, 6 to 96 (outside is
brought into range; none is the normal size). A run adds to the region's own `style` (bold or italic
for all of it). A reader trims runs to the length of the text and drops colours it
does not know. A text region with no `runs` is exactly a pre-rich-text region.

### 3e. Shapes and draw order (version 3)

A shape region has the kind `{"Shape": {...}}`; every field is optional and a missing
one takes its default: `kind` (`Rectangle`, `Ellipse`, `Triangle`, `Diamond`, `Polygon` or `Line`), `fill`
and `stroke` (a colour, or `null` for none), `stroke_width` and `corner_radius` (document
units, 0 to 40 and 0 to 1000; 0 is square corners, and it applies to a rectangle), and `dash` (`Solid`, `Dashed` or `Dotted`).

A `Triangle` has its apex at the middle of the top edge of the box and its base along the
bottom; a `Diamond` has its points at the middles of the four edges; a `Polygon` has `sides`
(3 to 24, default 6) points evenly round the ellipse that fits the box, the first at the top.

A `Line` runs corner to corner of the region's box: from the top left to the bottom
right, or, with `flip_x` (start on the right) and `flip_y` (start at the bottom), the other
ways round (both default to false and are left out when false). A box no more than one
unit thick in a direction is a level or upright line through its middle. `arrow_start` and
`arrow_end` (`None`, `Triangle`, `Open`, `Circle` or `Diamond`; default `None`) say what each
end carries; the head's length is six times the line width. A line has no inside, so `fill`
is unused; `corner_radius` is used only by a rectangle.

A colour is `"Auto"` (the program's choice for the use), `{"Theme": {"slot": 4, "shade": 2}}`
(a palette place: `slot` 0 to 9, `shade` 0 to 5, where 0 is the colour itself, 1 to 3 are
lighter and 4 to 5 are darker) or `{"Rgba": [47, 107, 214, 255]}` (exact; alpha 255 is
opaque). A place outside the palette reads as `"Auto"`. Numbers out of range are
brought into range.

Any region may have `z` beside `kind`: its draw order. A higher number is painted later,
so lies on top; regions with the same number keep their order in the list. It is left
out when 0 and never affects calculation, which follows list order.

### 3c. Pictures (version 2)

The image is stored in `worksheet.json` as the original PNG file's bytes in base64,
so saving never re-encodes it and opening never loses a pixel. (Separate files in the
container were considered and left for later: the container allows at most 8 entries,
and one JSON file keeps undo, copy and paste, and saving simple.) Text in `data` that
is not valid base64 opens as a picture with no image. The picture is drawn to fit its
box without stretching. Files from before pictures had content hold the bare string
`"Picture"`; the reader turns it into a picture with no image.

### 3a. Plot options and series styles (version 2)

Both are optional, and nothing is written for a setting left at its default.

`options` (all fields optional):

| Field | Values | Meaning |
|---|---|---|
| `kind` | `"xy"` (default), `"polar"` | `"polar"` draws radius against angle: the plot's `x` values are angles in radians (plain numbers, so `30 deg` works; a unit such as seconds is an error) and each series is a radius. In a polar plot `x_log`, `y_log`, the x and right-axis limits, and series on the right axis do not apply and are ignored; `y_max` is the outer radius. |
| `grid` | `true` (default), `false` | Grid lines. |
| `legend` | `"auto"` (default), `"show"`, `"hide"` | Auto shows it when there is more than one series. |
| `x_log`, `y_log` | `false` (default), `true` | Logarithmic axis: every value on it must be positive. |
| `x_min`, `x_max`, `y_min`, `y_max` | `{ "source": "…" }` | Axis limits as math sources, so they may carry units (`10 s`) or read a variable. Blank is automatic. A limit must have the axis's dimension and be below its partner; on a log axis it must be positive. |
| `y2_min`, `y2_max`, `y2_log` | as above | The same for the right-hand axis, which exists only while a series is on it; its limits are ignored otherwise. |
| `y2_label` | text | The caption of the right-hand axis. |

`styles` is a list by series position, shorter than `series` or absent when the rest
are plain; trailing defaults are not saved. Each entry (all fields optional):

| Field | Values | Meaning |
|---|---|---|
| `kind` | `"line"` (default), `"markers"`, `"line_markers"`, `"step"`, `"stem"`, `"bar"` | How the series is drawn. |
| `marker` | `"circle"` (default), `"square"`, `"triangle"`, `"cross"` | Marker shape. |
| `colour` | whole number 0 to 7 | Palette colour; absent means the series' place in the cycle. A larger number is dropped on reading. |
| `name` | text | Legend name; blank shows the expression. |
| `axis` | `"left"` (default), `"right"` | The vertical axis the series is measured on. The series on one axis must share a dimension; the right axis may differ from the left. A series asking for the right axis while none is on the left is drawn on the left. |
| `x` | text | A math source for this series' own x values; blank uses the plot's shared `x`. With every series having its own, the shared `x` may be blank. All x values of a plot must share a dimension. |

A reader meeting a `kind` or `marker` it does not know must refuse the plot, not guess.

## 4. A fuller example

```json worksheet
{
  "title": "Everything",
  "regions": [
    {
      "id": 1,
      "pos": { "x": 40.0, "y": 20.0 },
      "size": { "w": 160.0, "h": 32.0 },
      "kind": { "Math": { "source": "a := 2 hand" } }
    },
    {
      "id": 2,
      "pos": { "x": 40.0, "y": 80.0 },
      "size": { "w": 320.0, "h": 200.0 },
      "kind": { "Area": { "title": "Loads" } }
    },
    {
      "id": 5,
      "pos": { "x": 400.0, "y": 80.0 },
      "size": { "w": 260.0, "h": 170.0 },
      "kind": {
        "Plot": {
          "title": "Square",
          "x_label": "x",
          "y_label": "y",
          "x": { "source": "w := 1, 2..5" },
          "series": [ { "source": "w^2" } ],
          "options": { "grid": false, "y_max": { "source": "30" } },
          "styles": [ { "kind": "bar", "name": "squares", "axis": "right", "x": "w" } ]
        }
      }
    },
    { "id": 6, "pos": { "x": 0.0, "y": 300.0 }, "size": { "w": 260.0, "h": 170.0 }, "kind": { "Table": { "name": "loads", "columns": [ { "header": "x", "unit": "m" }, { "unit": "kN" } ], "rows": [ [ "1", "10" ], [ "2", "20" ] ] } } }
  ],
  "next_id": 7,
  "unit_system": "Uscs",
  "custom_units": [
    {
      "symbol": "hand",
      "dimension": { "length": 1, "mass": 0, "time": 0, "current": 0, "temperature": 0, "amount": 0, "luminosity": 0 },
      "to_si_scale": 0.1016,
      "definition": "4 in"
    }
  ],
  "page": { "paper": "Letter", "landscape": true, "margin_mm": 12.5 }
}
```

## 5. Custom units

Each entry has a `symbol`, a `dimension` (whole-number exponents of length, mass,
time, current, temperature, amount and luminosity) and a `to_si_scale`: a value in
the unit times the scale is the value in SI. An optional `definition` holds what
the user typed to define it (`4 in`), for showing and editing; the scale and
dimension are what count, and a file may leave `definition` out. The symbol must start with a letter or
underscore, then letters, digits or underscores (at most 32 characters); it must
not be a built-in unit, a function or a constant, and must not repeat. The scale
must be finite and greater than zero. A file that breaks these rules is refused,
and the message names the unit. At most 1,000 units.

## 6. The page

`paper` is `"A4"` or `"Letter"`; `landscape` is true or false; `margin_mm` is the
same margin on all four sides, from 0 to 60. Each may be omitted. A margin outside
the range is clamped on reading.


The page may also have `background` (`"plain"` default, `"grid"`, `"lines"` or `"dots"`,
drawn every quarter inch), `tint` (the paper colour: `"white"` default, `"cream"`,
`"grey"` or `"blue"`) and `print_background` (default false). Each is omitted when it
has its default value. Exports are plain white unless `print_background` is true.

### 6a. Headers and footers

There are none: text printed on every page lives on a page master (6c). A footer is a text block on
the master holding `{page}` and `{pages}`; a different first page is page 1 using another master. A
file that still has a `headers` entry opens, and the entry is ignored. There is deliberately no date
field.

### 6b. Pages

Pages are not stored one by one. A page is a stretch of the layout, `height + 24` units
tall (the page height and the gap between pages), and a block belongs to the page its
top is on. `pages` is the least number of pages: blank pages added by hand stay, and
blocks further down make more. Adding, moving and removing a page changes the blocks'
`pos.y` by whole pages and sets `pages`; there is no other record of it. A file with no
`pages`, or with 0, has one. At most 1000.

### 6d. Document data

`properties` is a list of `{ "name": "rev", "value": "P01" }` (omitted when empty): named text that
describes the document, edited in the Document data window (Worksheet > Document data). A name is letters, digits and
underscores, starting with a letter or an underscore, is used once, and is not `page`, `pages` or
`title`; a value is one line of at most 256 characters; at most 64. A field `{rev}` shows the value,
and wins over a variable of the same name (after the three built-in names). An empty value is blank in
a print and shown as typed, flagged, in Draft view. A repeated or unusable name refuses the file.

### 6c. Page masters

`masters` is a list of `{ "id": 1, "name": "Standard", "regions": [ ... ] }` (omitted when
empty), and `page_masters` a list with one entry per page from the first: a master's `id`, or
`null` for none (omitted when empty). Pages past the end of the list use its last entry, so a list
with one master `id` puts it on every page, including pages that only exist because content reaches
that far; a list is written as short as it can be. A master's `regions` are
ordinary blocks, but only text, shapes and pictures; their positions are measured from the page's
top left corner. Block numbers are shared with the pages' own, so a number is never used twice. At
most 64 masters. A master with a calculation on it, a repeated number, or too many masters
refuses the file; a page that names a master the file lacks uses none and is reported. See
`PAGE_MASTERS.md`.

## 7. Limits and repairs

A reader treats a file as untrusted. OpenCalc enforces:

| Limit | Value |
|---|---|
| File size | 128 MB |
| Archive entries | 8 |
| `worksheet.json` / `manifest.json` inflated | 64 MB / 64 KB |
| Regions | 50,000 |
| Text in any one field | 65,536 characters |
| Plot series | 8 |
| Custom units | 1,000 |
| Position | within ±1,000,000 of the origin; non-numbers become 0 |
| Size | greater than 0 and at most 100,000; otherwise the region type's default |

What can be repaired safely is, and is reported once when the file is opened:
a `next_id` that is too low, an unusable position or size, a plot with no series
(one blank series is added), a margin out of range. What cannot is refused with a
reason: a damaged archive, a missing part, a format newer than the program
understands, duplicate region ids, a bad custom unit, or a limit exceeded.

## 8. Versions

| Version | Program | Change |
|---|---|---|
| 1 | OpenCalc 0.0.1 | First version. |
| 2 | OpenCalc 0.0.1 | Plots gain `options` and `styles` (section 3a). A version 1 file reads unchanged; the number moves so that a program that only knows version 1 refuses a version 2 file instead of dropping the plot settings. |

When the format changes in a way older programs cannot read, `format_version` goes
up and a migration is added that turns version N into N + 1. A new program opens
every older version; committed example files of each version (`tests/fixtures/`) are
loaded by the tests for as long as the program exists.

## 9. Recovery files

While a worksheet has unsaved changes, OpenCalc writes them to `<name>.ocalc.recovery`
beside the file (or in its own folder for a worksheet that was never saved). A
recovery file has exactly the format above. It is deleted when the worksheet is
saved or closed; if one is found at the next start, the program offers to restore it.

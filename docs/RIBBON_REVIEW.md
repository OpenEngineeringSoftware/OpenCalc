# Ribbon review, 17 November 2026

Status: **in progress.** A review of the ribbon on branch `ui/ribbon-first` before it is
called production quality. See "Progress" at the end for what is done. Companion to `RIBBON_MAP.md` (what is on it) and
`UI_STRUCTURE.md` (why). Earlier reviews that touch the ribbon: `UX_REVIEW.md` sections 3 and 4,
`CONTROLS_REVIEW.md`.

Method: rendered every ordinary tab and every contextual tab with its kind selected
(`smoke/shots_ribbon.rs`, 1280x780), cropped the ribbon and read it at 2x; then read
`ribbon/` and `panels/ribbon_host/`. Not tested: real pointer and keyboard feel, the Slate
palette, high-DPI.

Severity: **H** looks broken or misleads, fix before release. **M** a professional user would
notice. **L** polish.

## 1. Verdict

The bones are right. The ribbon is data, every item is a command with one label and icon, the
contextual tabs follow the selection and come back correctly, greyed buttons say why, and the
fixed-height hosted controls keep the band from jumping. The large and small buttons are clean
and evenly spaced.

What keeps it from looking finished is mostly at the level of the hosted controls and the
arrangement, not the framework:

1. A few visible defects: truncated drop-downs, a note drawn over a text box, text that sits
   high in every one-line field (section 2).
2. Three control choices that are the wrong kind of control for what they do: the unit-system
   split button, the result-unit menu, and "Set height" plus a greyed number (section 3).
3. Prose on the ribbon. Nine groups explain themselves in a grey sentence that takes a whole
   row ("A math region can set its own.", "Drawn behind those pages"). Professional ribbons
   explain in tooltips and use the row for a control or a live state readout (section 3.6).
4. Home and Worksheet split the calculation work between them, and Draw holds aligning, which
   is mostly done to math regions. A small reshuffle gives each tab one clear job (section 5).
5. Missing finish that users expect from a ribbon: collapse, keyboard access, descriptive
   tooltips, distinct icons (section 7).

## 2. Defects seen in the pictures

| # | Sev | Where | What | Fix |
|---|---|---|---|---|
| D1 | H | Plot > Series style, Colour; Plot > Show, Legend | Both drop-downs show "Aut..." because the row is too narrow (Colour loses 56 px to the "..." popover button; Legend is in a 110 px group). | Widen Plot > Show to about 150 and give Colour the full row (move the axis popover, see 6.4). Add a test that no hosted drop-down truncates its current text. |
| D2 | H | Picture > Description | The note "No image yet (PNG, up to 2 MB)" is painted over the bottom edge of the description box. The box is two rows high plus a 1 px inset, then the note's row starts inside it. | Make the box exactly `2 * ROW_H - 2` and start the note row at `2 * ROW_H` (`ribbon_host/picture.rs`). |
| D3 | M | Every one-line field in the ribbon (Plot title, x, y, captions; Table name, heading, unit; Data box label; Master name) | The text sits about 1.5 px above centre, so it does not line up with its caption or with the text in drop-downs beside it. `kit::field` uses a 2 px vertical margin in a 22 px row; a 12 px font needs about 3.5. | Compute the vertical margin from the row height and the font's row height in `kit::field`. |
| D4 | M | Picture > Remove image | Enabled when the picture is empty. | Enable only when the picture has an image (`registry.rs`, `needs_kind`). |
| D5 | M | Page > Margins | Shows "20.0 mm" but only whole millimetres are kept (`as u8`). | `max_decimals(0)`; better, see 3.4. |
| D6 | M | Table > Edit cells | Not lit while cells are being typed in, so the ribbon does not show the mode you are in. | Make `TableEditCells` active while `canvas.table_cell` is set. |
| D7 | L | Text > Font colour | "Default" is drawn as the red-slashed "none" swatch, which reads as "no colour". | Show the automatic colour itself (or an "A" with a colour bar, the usual font-colour face). Keep the slash for No fill / No outline. |
| D8 | L | `theme.rs` metrics | The comment "A small ribbon button (22) plus the frame's 2 px margins..." sits on `STATUS_BAR`, not on anything it describes. | Move or delete it. |

## 3. Are the controls the right kind?

### 3.1 Unit system: a split button for a state (H)

Worksheet > Unit system is a large split button: the face "runs the last pick", the arrow lists
SI, USCS, CGS. A split button is for repeating an action (paste, insert the last shape). The
unit system is a state with one current value, so pressing the face does nothing useful (it
re-applies what is already set), and the lit face reads as "a toggle that is on".

Use a labelled drop-down like Notation: `System [SI ▾]`. It then shares a group with Define
unit and Manage units (see 5.2), and the "Unit system" group of one control goes away.

### 3.2 Result unit: a second drop-down style (M)

Math > Unit is a `Cell::Menu` drawn in the ribbon's flat button style (no well, ribbon chevron),
directly beside the Result group's well drop-downs. Two drop-down looks on one tab, and the Unit
group is one control with two empty rows under it.

Make it the third row of the Result group, as a hosted `kit::dropdown` captioned "Unit", and put
"Same as worksheet" in the stack with More decimals and Fewer decimals (renamed "Reset format").
Result then reads Notation / Decimals / Unit, which is the whole of "how this result is shown"
in one place, and the Unit group goes.

### 3.3 Set height plus a greyed Height (M)

Text > Region and Data box > Region use a checkbox "Set height" and a number that is greyed until
it is ticked, and the vertical-alignment buttons in Paragraph are greyed until that checkbox in a
different group is ticked. One setting, three controls, two groups.

Use one number field that accepts "Auto" (blank or the word), the convention the plot limits
already use ("blank for automatic"): `Height [Auto]`. Typing a number sets the height; clearing
it goes back to automatic. Put the three vertical-alignment buttons on the same row or the row
below, so the dependency is visible where it is.

### 3.4 Single margin value (M)

Page > Margins is one number for all four sides. Engineering calculation sheets usually have a
wider binding edge and a title block; one value will not do for long. Make it a drop-down of
presets (Normal 20, Narrow 12.7, Wide 25, Binding 30/20) plus "Custom margins..." opening a
small dialog with four fields. Same width, and the custom case does not need a form on the
ribbon (rule 6).

### 3.5 Other control choices

| Sev | Control | Now | Better |
|---|---|---|---|
| M | Text > Size | A drop-down of fixed sizes | An editable combo (type 13, or pick), as every word processor does. Keep "Default". |
| M | Plot > Series style, Colour | A drop-down of "■ 1".."■ 8" | The colour well used for shapes and text, with the plot palette as its first row. `CONTROLS_REVIEW.md` 3.3 asked for one colour control everywhere. |
| M | View > Show (Grid, Snap, Labels, Warnings, References) | Lit toggle buttons | Checkboxes. They are a list of on/off options, and the Plot tab's Grid is already a checkbox: today the same idea has two looks. Keep lit buttons for formatting toggles (B/I/U, alignment) where a lit icon is the convention. |
| M | Text > Insert value | A drop-down whose face says "Insert value..." with a sentence above and below | A large or small menu button "Insert value" (`{x}` icon, chevron). It is a command that opens a list, not a setting with a value, so it should not look like one. Move both sentences to its tooltip. |
| L | Shape > Line (dash) | Words: Solid, Dashed, Dotted | The same list drawn as line samples. |
| L | View > Print view | One large toggle in a group called "Mode" | Two buttons "Draft" and "Print" side by side, one lit, so both states are named. Or keep the toggle and move it into Show. A one-item group is weak either way. |
| L | Table > Column > Unit | Free text | A combo that suggests units and marks an unknown one; the parser already knows them. |

### 3.6 Prose on the ribbon (M)

These rows hold a sentence that explains rather than a control or a state:

| Tab > group | Sentence | Keep? |
|---|---|---|
| Worksheet > Results | "A math region can set its own." | Tooltip |
| Text > Insert | "A calculated value", "Written {name} in the text" | Tooltip (see 3.5) |
| Table > Table | "The table defines this name" | Tooltip on Name |
| Master > Master | "Drawn behind those pages" | Tooltip |
| Page > Master | "Page 1 uses", "No masters yet" | Replace with a caption: `Master [None ▾]` |
| Shape > Arrows | "Only a line has arrowheads" | Tooltip on the greyed lists (they already grey) |
| Text > Font | "To all the text" / "To the marked characters" | Keep: live state that changes what the buttons do |
| Table > Table | "3 rows, 2 columns" | Keep: live state |
| Master > Master | "Used by 1 page" | Keep: live state |

Rule of thumb for `RIBBON_MAP.md`: a row may hold a control or a live readout, never a static
explanation.

## 4. Sizes and spacing

| Sev | Finding | Fix |
|---|---|---|
| M | Groups have no inner side padding: hosted captions start about 5 px from the separator, and a group of fields looks cramped next to a group of large buttons, which have their own padding. | 6 px padding inside each group, both sides (in `panel_ui`), and measure it in the width test. |
| M | Stacked wells nearly touch: three 22 px rows with no gap leave about 2 px between one field's border and the next. | Draw wells 20 px high centred in the 22 px row (4 px between borders), without changing the ribbon height. |
| M | Ragged right edges inside groups: Page setup (drop-downs full width, Margins 80), Shape > Shape (drop-down full, Corners 72), Shape > Style (Fill 112, Line full). | Within a group, either every control fills the row, or numbers get the drop-downs' width. Pick one rule and apply it in `kit`. |
| L | Caption widths vary by group: 34, 40, 44, 46, 50, 56, 58, 72 px. Page setup gives "Size" 72 px of space. | Two widths: short (44) and long (72); use long only where a caption needs it. |
| L | Hosted group widths are hand-set constants (`Custom::width`) that do not follow the content, which is how D1 happened. | Keep them fixed (the ribbon must not shift), but assert in a test that each group's content fits its width with the longest value it can show. |
| L | Large-button labels split at the middle space: "Recalculate / all", "Move Page / Up". | Prefer a short label ("Recalculate") or set the break explicitly in the command table. |
| L | Title case on four labels: "Add Page", "Move Page Up", "Move Page Down", "Remove Page". Everything else is sentence case. | "Add page", "Move page up", ... |

## 5. Arrangement: tabs and groups

### 5.1 What is wrong with the current split

- **Calculation is split across two tabs.** Home has Calculate and Check; Worksheet has unit
  system, result defaults and custom units. A user setting up a calculation visits both.
- **Worksheet is thin and mixed.** Four groups, one of them a one-control split button, one a
  single "Document data" button that is about the report, not the calculation.
- **Aligning is on Draw.** Align horizontally/vertically and Separate regions are used mostly on
  math regions; an engineer tidying a calculation will not look on a tab named for shapes.
- **Draw spends 700 px on six large shape buttons.** Large buttons are for a group's main action
  (`RIBBON_MAP.md` rule 5). Six equal shapes are a gallery.
- **Insert does not hold the two most common insertions.** Math region and Text region are only on
  Home (rule 3). A new user who opens Insert to add text does not find it.
- **One-item groups**: Insert > Functions, Worksheet > Document, Worksheet > Unit system, View >
  Mode, Math > Unit, Math > Region (Border). Each costs a separator and a title for one button.
- **Help is a whole tab for two buttons.**

### 5.2 Proposed tabs

Seven ordinary tabs become six; contextual tabs unchanged in number.

| Tab | Groups (large items in bold) |
|---|---|
| **Home** | Clipboard: **Paste**, Cut, Copy, Duplicate · Regions: **Math region**, **Text region** · Edit: Find, Replace, Select all · Arrange: Align horizontally, Align vertically, Separate regions, Lock, Tag, Delete (two stacked columns) |
| **Insert** | Regions: **Math**, **Text** (repeated from Home; see 5.3) · Data: **Matrix**, **Range**, **Table** · Objects: **Plot**, **Picture**, **Data box**, **Area** · Calculation: **Solve block**, **Program**, **Function** |
| **Draw** | Shapes: a 3 x 2 grid of small shape buttons (icon and label), or a gallery · Order: the four order commands |
| **Calculate** (was Worksheet) | Calculate: **Recalculate**, Automatic calculation · Check: **Run checks**, Next problem, Previous problem · Units: `System [SI ▾]`, Define unit, Manage units · Results: Notation, Decimals |
| **Page** | Page setup: Size, Orientation, Margins (presets) · Background: Pattern, Paper colour, Print the background · Pages: **Add page**, Move up, Move down, Remove · Master: `Master [None ▾]`, New master, Use on all pages, **Edit master** · Document: **Document data** |
| **View** | Zoom: Zoom in, Zoom out / Fit page, 100% (2 x 2) · Show: Draft or Print, then checkboxes Grid, Snap, Labels, Warnings, References · Panes: **Navigation pane**, **Problems pane**, Reset layout (small) |

Help moves to a "?" button at the right end of the tab row (Shortcuts, User guide, About), which
also leaves room for the collapse button (7.1). If the Help tab is kept, give it the user guide
and a "Report a problem" link so it is not two buttons.

Why these moves:
- **Calculate** gathers everything about the worksheet as a calculation (when it runs, whether it
  is right, its units, how results read) and gives Home back to everyday editing. Recalculate is
  rarely pressed with automatic calculation on, and Ctrl+F9 stays.
- **Document data** goes to Page because its main use is filling the masters' title blocks, which
  live there.
- **Arrange on Home** puts align and lock beside the other region housekeeping, where a math
  user looks. Draw keeps what is about shapes.
- Page width: Page is the widest tab. With the Master group's two notes replaced by one captioned
  drop-down and margins as a drop-down, it still fits 900 px; check with the existing width test.

### 5.3 Rule 3 ("a command sits on one ordinary tab at most")

Worth one exception: the Insert tab should list everything that can be inserted, including the
two that Home also has. Duplication of an insertion is harmless; not finding it is not. Suggest
rewording rule 3 to "...at most, except that Insert lists every kind of block".

### 5.4 Contextual tabs

| Tab | Change |
|---|---|
| Math | Result: Notation, Decimals, Unit + stack More decimals, Fewer decimals, Reset format (3.2). Symbols: let the flyout work when a math region is selected but not being typed in (start editing at the end, insert); add operators (≤ ≥ ≠ ± × · √ ∑ ∫ ∂ ∞ °) next to the Greek letters (`UX_REVIEW.md` 6.7). Fold Border into a Region group with Lock and Tag repeated, so the tab has no one-button group. |
| Text | Font: editable size, and **superscript and subscript** (m², H₂O are everyday in engineering text). Region: one Height field with Auto (3.3). Rename the Insert group "Field" so it does not echo the Insert tab, and make it a menu button (3.5). |
| Shape | Add a **Size** group: width and height numbers (and rotation if shapes get it). Engineering sketches need exact sizes; dragging is the only way today. |
| Plot | Rename the duplicate captions: the data field "x" and the axis caption "x" are different things with the same label, likewise "y". Use "x values" / "y values" for data and "x title" / "y title" (or an Axis titles group) for captions. Add Size (width, height): a report wants its plots the same size. Move the "..." series popover to a small labelled button "Axis..." in the Series group (it holds the axis and own x values, which belong to the series). |
| Picture | Fix D2 and D4. Add Size: width, height, keep proportions, reset to the image's size. Rename "Choose image" to "Change image" once one is set. |
| Table | Notes to tooltips (3.6). Consider per-column decimals next to Unit; a results table often needs it. Rename the CSV group "Data". |
| Data box | Fine apart from the shared Height change (3.3). |
| Master | Notes to tooltips. Consider an Insert field menu here (page number, document data), since the Master tab is where a title block is built. |

**Several blocks of one kind.** Today two shapes, two plots or two pictures have no tab
(`selected_kind`, `_ if several => None`), so you cannot restyle several shapes at once.
Showing the tab and applying a change to all of them (showing "Mixed" where they differ, as the
font size already does) is what users of any drawing tool expect. Fields that only make sense
for one (plot series, table columns) can grey.

## 6. Visual language

| Sev | Finding | Fix |
|---|---|---|
| M | Red is the "on" colour: ticked checkboxes are filled red (Grid, Wrap text), contextual tab titles and their bar are red. In an engineering tool red can read as error. **Correction:** this was a deliberate family decision (`CONTROLS_REVIEW.md`, 15 Nov: red fills as OpenDraft's teal), which postdates the "red for the logo only" note in `UI_REVIEW_FINDINGS.md`. Left as it is; a question for James. | If wanted: the neutral selection token for checkboxes, and a neutral contextual tab title with the accent bar. |
| M | Icons used twice for different commands: Matrix and Table; Range and Select all; Copy and Duplicate; Area and Border; Data box and Functions; Picture and Print view; Warnings and Problems pane; Result unit and References; SI/USCS/CGS and Limits (all the ruler); Fit and 100%. Program uses a sliders icon, Solve block a wrench. | One icon per meaning (`UX_REVIEW.md` 4.5 listed half of these). Matrix brackets, `a..b` for Range, braces for Program, an equals-with-x for Solve block, a page with a magnifier for Print view, a fit-to-page frame for Fit. |
| L | The "Symbols ▾" title arrow is the only panel flyout launcher, and it opens the same thing as the big Greek letters button beside it. | Drop the title arrow; the button is enough. Or make the title arrow the general "more settings" launcher on every group that has a dialog (Page setup → custom margins; Results → Units dialog). |
| L | Hover on an unselected tab only changes text colour. | A faint hover fill as on ribbon buttons. |

## 7. What a production ribbon also needs

| # | Sev | Item | Note |
|---|---|---|---|
| 7.1 | H | **Collapse the ribbon** to its tab row (double-click a tab, Ctrl+F1, a chevron at the right end), expanding as an overlay when a tab is clicked. | Chrome is 203 px; at 900 x 600 the page gets about 375 px (`UX_REVIEW.md` 3.1). Remember the choice in settings. |
| 7.2 | H | **Keyboard access.** No way to reach a ribbon control without the mouse: no KeyTips (Alt shows letters on tabs, then on items), no F6/F10 into the ribbon, no arrow-key movement along a tab. | KeyTips fit the data model well: derive a letter per tab and per item, with overrides in `defs.rs`. Every command having a shortcut is not enough for the hosted settings. |
| 7.3 | M | **Descriptive tooltips.** A tooltip is the label plus the shortcut. A professional tooltip adds one sentence saying what the command does ("Recalculate: works out every result again, even ones that look current"). | Add a `description` column to the command table, next to label and icon, so the context menu and Shortcuts can use it too. |
| 7.4 | M | **Accessible names** for the custom-painted buttons, tabs and swatches (`UX_REVIEW.md` 8.2). | `Response::widget_info` in `small_button`, `large_button` and the tab strip covers most of it. |
| 7.5 | M | **Narrow windows.** The only rule is "fits 900 px". Below that, or with larger text, groups are cut off. | Collapse groups right to left into a single drop-down button each (the usual ribbon scaling), or at least let the band scroll horizontally. |
| 7.6 | L | Remember the last ordinary tab and the collapsed state between runs. | |
| 7.7 | L | Ribbon band brightness competes with the page (`UX_REVIEW.md` 3.4). | Try the band one step darker (`surface`) and check the hosted wells still stand out. |
| 7.8 | L | The ribbon tab "Home" and the document tab "Home" (the start page) share a name (`UX_REVIEW.md` 3.5). | Rename the start page tab "Start", or the ribbon tab "Edit"; Start is the smaller change. |

## 8. Suggested order of work

1. **Defects** D1 to D8 and the field text centring. Small, visible, no design decisions.
2. **Control fixes** 3.1 to 3.3 and the prose rows (3.6), with the red-to-neutral checkbox. These
   change how the ribbon reads more than anything else.
3. **Spacing** (section 4): group padding, well height, one width rule, a truncation test.
4. **Reshuffle** (section 5.2) and update `RIBBON_MAP.md`, `UI_STRUCTURE.md` and the defs tests.
5. **Icons and tooltips** (6, 7.3).
6. **Collapse and keyboard** (7.1, 7.2, 7.4).
7. **New settings**: Size groups, superscript/subscript, operators, multi-select tabs. These are
   features rather than polish; confirm each before starting.

## 9. Questions for James

1. Rename Worksheet to Calculate and move Calculate and Check there (5.2)?
2. Help as a "?" button instead of a tab?
3. Allow Insert to repeat Math region and Text region (5.3)?
4. Contextual tab colour: neutral title with an accent bar, or a distinct non-red hue?
5. KeyTips (7.2): wanted for the first release, or later?

## Progress

**Done 2026-11-17** (uncommitted on `ui/ribbon-first`):

- Defects D1 to D8: plot lists no longer truncate (the series popover moved to the Series
  group, Show widened); the picture note no longer overlaps its box; field text sits level
  with captions; Remove image greys with no image; Margins shows whole millimetres; Edit cells
  is lit while typing in a cell; the automatic text colour shows the page's ink; stray comment
  gone.
- Controls: unit system is a drop-down (Calculate > Units); the result unit is the third row of
  Math > Result in the same well style ("Automatic (kN)"), and "Same as worksheet" went (each
  list has its "Worksheet (...)" entry); a text block's height is one field with an Auto
  button, with vertical alignment beside it in Region; Insert value is a large menu (group
  "Field"); View > Show is checkboxes, with Print view among them.
- Prose rows moved to tooltips (Results, Field, Table name, Master, Page > Master, Arrows).
- Spacing: 2 px more inside each group; fields, lists and colour wells 20 px in their 22 px
  rows; checkboxes centred on their row (the shared widget, so dialogs too); numbers and colour
  wells can fill their row; sentence-case page labels; "Recalculate", "Next problem",
  "Previous problem".
- Arrangement as 5.2, except Help stays a tab: Home (Clipboard, Regions, Edit, Arrange), Insert
  (Regions, Data, Objects, Calculation), Draw (Shapes grid, Order), Calculate (Calculation,
  Check, Units, Results), Page (... Master, Document), View (Zoom, Show, Panes). Math > Region
  holds Border, Lock, Tag. Rule 3's Insert exception is in the test.
- Icons: one per meaning for the pairs listed in section 6 (Matrix, Range, Select all,
  Duplicate, Border, Functions, Print view, Problems pane, Limits, Fit, 100%, Solve block,
  Program, Define unit, New master).
- Code: the split button, menu cell and `UnitsShowInMenu` command are gone; hosted groups can
  show ribbon commands (`kit::command`); `RIBBON_MAP.md`, `UI_STRUCTURE.md` and the roadmap
  updated.

**Not done yet:** the colour well for plot series (needs the series colour to hold any colour,
not a palette index); editable font size; superscript and subscript; Size groups for shape,
plot and picture; multi-selection tabs; operators in Symbols; Help as a "?" button; ribbon
collapse; KeyTips; descriptive tooltips; accessible names; narrow-window scaling; the red
accent question (section 6).

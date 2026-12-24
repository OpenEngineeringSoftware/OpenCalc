# Ribbon map

Status: **built (ribbon first, 2026-11-16; tabs rearranged after `RIBBON_REVIEW.md`,
2026-11-17).** The ribbon holds every command and every setting;
which surface holds what, and why, is in `UI_STRUCTURE.md`. This replaces the 2026-11-12 layout,
in which the ribbon held commands only and every setting of a selected block was in a
Properties side panel.

The tab names and groups below are **our own, organised by task**; they are not a copy of any
other product's ribbon. The ribbon is data in `ribbon/defs.rs` and `ribbon/defs/contextual.rs`.

## Rules

1. **One task per ordinary tab.** A tab answers "what am I doing": everyday editing,
   inserting, drawing, calculating and checking, laying out the printed page, or changing the
   view.
2. **One contextual tab per kind of block.** It shows only while that kind is selected, holds
   everything that kind has, and the ribbon switches to it (`UI_STRUCTURE.md` rule 3). Its
   title is in the accent colour, after the ordinary tabs.
3. **A command sits on one ordinary tab at most.** (A test checks it.) The one exception:
   Insert lists every kind of block, so it repeats Math region and Text region from Home. A
   contextual tab may repeat one the selection needs close at hand (the draw order on the Shape
   tab, Functions on the Math tab); the right-click menu repeats commands too.
4. **No near-empty ordinary tab.** Every ordinary tab but Help holds at least four controls in
   at least two groups (a test checks it).
5. **Large buttons for the main action of a group**, small stacked rows for the rest. Settings
   with a value (a list, a field, a colour, a number) are **hosted controls** (`Column::Custom`):
   at most three rows of one small-button height, so the ribbon never grows (a test checks
   every tab, contextual ones with their kind selected). A hosted group may show ribbon
   commands among its controls (`kit::command`: same look, enablement and tooltip). A row
   holds a control or a live readout ("3 rows, 2 columns"), never a sentence that explains:
   explanations go in tooltips. On/off options are checkboxes; lit buttons are for formatting
   toggles (bold, alignment) and panes.
6. **No form in the ribbon.** A setting that needs several fields together is a dialog opened
   from a button (Document data, Units). A rare setting goes in a popover from a small button
   (a plot's axis limits and log scales, a series' own x values).
7. **Everything fits the narrowest window** (900 px). A test draws each tab and measures it.
8. File commands, Undo and Redo, Options and the recent list are not ribbon items: they live in
   the File menu and the quick access toolbar.

## Ordinary tabs

| Tab | Group | Contents |
|---|---|---|
| **Home** | Clipboard | Paste (large), Cut, Copy, Duplicate |
| | Regions | Math region (large), Text region (large) |
| | Edit | Find, Replace, Select all |
| | Arrange | Align horizontally, Align vertically, Separate regions; Lock, Tag, Delete |
| **Insert** | Regions | Math region, Text region (large; as on Home) |
| | Data | Matrix, Range, Table (large) |
| | Objects | Plot, Picture, Data box, Area (large) |
| | Calculation | Solve block, Program, Functions (large; Functions opens the Functions list) |
| **Draw** | Shapes | Rectangle, Ellipse, Line, Triangle, Diamond, Polygon (a 2 x 3 grid; pick one, then drag on the page) |
| | Order | Bring to front, Bring forward, Send backward, Send to back |
| **Calculate** | Calculation | Recalculate (large), Automatic calculation (toggle) |
| | Check | Run checks (large; opens the Problems pane), Next problem, Previous problem |
| | Units | System (SI, USCS, CGS), Define unit, Manage units |
| | Results | The worksheet's default notation and decimals |
| **Page** | Page setup | Size, Orientation, Margins |
| | Background | Pattern, Paper colour, Print the background |
| | Pages | Add page (large), Move page up, Move page down, Remove page |
| | Master | The master of the page in view, New master, Use on all pages; Edit master (large; makes one if the page has none) |
| | Document | Document data (large; the window that names and fills in project, revision, checked by, which the masters' title blocks show) |
| **View** | Zoom | Zoom in, Zoom out; Fit, 100% |
| | Show | Checkboxes: Print view (also in the status bar), Grid, Snap; Labels, Warnings, References |
| | Panes | Navigation pane, Problems pane (large), Reset layout |
| **Help** | Help | Shortcuts, About (User guide returns when it is written) |

## Contextual tabs

| Tab (shows while) | Group | Contents |
|---|---|---|
| **Math** (one or more math regions) | Result | Notation and Decimals (each "Worksheet (…)" or its own), Unit ("Automatic (kN)" or a unit of its kind); More decimals, Fewer decimals |
| | Symbols | Greek letters (large, opens a flyout; while typing) |
| | Functions | Insert function |
| | Region | Border, Lock, Tag |
| **Text** (one text region) | Font | Size; Bold, Italic, Underline, Colour (on the marked characters, else all the text) |
| | Paragraph | Align left, centre, right; Wrap text; what a long line does |
| | Region | Fill; Height (a number, with Auto lit while it is as tall as the text); Vertical: top, middle, bottom (with a set height); Border |
| | Field | Insert value (large menu): document data, page fields, calculated values, written `{name}` |
| **Shape** (one shape) | Shape | Kind; Corners (a polygon's Sides) |
| | Style | Fill, Outline and line width, Line (solid, dashed, dotted) |
| | Arrows | Start and End heads (lines only) |
| | Order | The draw order, as on Draw |
| **Plot** (one plot) | Plot | Type, Title, x values (angles for polar) |
| | Series | Which series, add, remove, a popover with the axis it is measured on and its own x values; its values; its legend name |
| | Series style | Draw (line, markers, ...), Marker, Colour |
| | Axes | x and y captions; Limits popover (limits, right axis caption, log scales) |
| | Show | Grid, Legend, Explore (the larger plot view) |
| **Table** (one table) | Table | Name; its size |
| | Cells | Edit cells (large; starts typing in place), Insert row, Delete row, Insert column, Delete column (at the cell being typed in, else the end) |
| | Column | Which column (the one being typed in), its Heading and Unit |
| | CSV | Import CSV, Export CSV |
| **Picture** (one picture) | Image | Choose image, Remove image (large) |
| | Description | What the picture shows, for anyone who cannot see it |
| **Data box** (one data box) | Data | Which document data it shows, its value, Document data... |
| | Label | The label beside the box, its width |
| | Paragraph, Region | As on the Text tab (no fill) |
| **Master** (a page master is being edited) | Master | Its name, how many pages use it |
| | Close | Close master (large), Delete master |

Fill and outline use a colour picker: Automatic, none, the palette with its shades, standard
colours, and exact RGBA with hex.

## Typing on the page

A table's cells are typed in place: double-click a cell (or Enter, F2, or Edit cells), then Tab
and Shift+Tab move along the row (Tab past the last cell adds a row), Enter and the arrows move
down and up, Escape ends. Each cell is one undo step.

## Status bar

Left: page, calculation state (or "Ready" with no worksheet), problem counts (a click opens the
Problems pane). Right, left to right: Grid and Snap toggles, Print view toggle, Fit, the zoom
slider and the percentage. A toggle that is on is lit (the pressed fill), in the status bar and on
the ribbon alike. A greyed ribbon button says in its tooltip what it is waiting for
(`Registry::why_not`).

# UX / UI review, 15 November 2026

Status: working note (untracked). Branch `feat/nav-dock`. Findings only: no product code was changed.
Supersedes `UI_REVIEW_FINDINGS.md`, most of which has since shipped (section 9 says which parts).
Update 2026-11-16: section 5 (the right panel) and questions 1 and 2 of section 11 are answered by the ribbon-first structure in `UI_STRUCTURE.md`: the block's settings are on contextual ribbon tabs, the right pane lists problems only and starts closed, and table cells are typed on the page (5.2).

## 1. How this was done

I rendered the real app through the headless harness (`smoke/shots.rs` style, software rasteriser) and looked at about 45 screens: every ribbon tab, the File menu, Options, Units, Shortcuts, About, Insert Matrix, both context menus, Element tab for each block kind (math, plot, table, shape, picture, multi-select), editing with autocomplete, errors, stale results, a blank worksheet, the Home page, and 900x600 as well as 1280x780. Findings that rest on code reading alone are marked (code).

Limits: a still picture says nothing about hover feel, animation, tooltip timing or real input. A hairline white line under the title bar appears in every capture; the app clears to `base`, so I treat it as a rasteriser artefact, not a bug. Pictures are in the session scratchpad and will not survive a reboot; regenerate them with `OPENCALC_SHOTS=<folder> cargo test -p opencalc-app shots -- --ignored`.

Severity: **H** = hurts the main task or looks broken. **M** = friction or inconsistency. **L** = polish.

## 2. Verdict

The foundation is good: one token system, one command registry behind menus, ribbon, context menu and tooltips, clear stale-result warnings, a readable Problems list, a sensible Home page, and a page that looks like paper. It does not yet feel professional for four reasons:

1. **The shell is heavy and does not adapt.** About 203 px of chrome (26% of a 780 px window, 34% of a 600 px one), two side panels open by default, and nothing collapses. At the default size the page does not fit.
2. **The same thing looks different in different places.** Three dialog styles, two form layouts in the Element panel, bordered and borderless text fields, three error icons.
3. **Weak affordances.** Text fields and checkboxes barely read as controls; the whole Functions list looks disabled; whole ribbon tabs are greyed out.
4. **Thin guidance and efficiency for the core act**: typing calculations. Blank sheet has no hint, autocomplete is a single tooltip, one mistake is reported four times, a definition shows no value.

Fix order (details in section 8): consistency and affordance quick wins first, then responsive layout, then the Element panel's form system and table editing, then the editor.

## 3. Shell and layout

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 3.1 | H | Chrome is 32 (title) + 25 (ribbon tabs) + 90 (ribbon) + 26 (document tabs) + 30 (status) = 203 px. At 900x600 the page area is about 375 px high. | `theme.rs` `metrics`; `app/frame.rs` | A collapsible ribbon (double-click a tab, Ctrl+F1; auto-collapse below about 700 px high, showing only the tab row and expanding as a popup). Merge document tabs into the title row or drop the separate Home tab strip on small windows. |
| 3.2 | M | **Corrected after running the real app:** it opens fitted to width (88% at 1280 px with both panels), so the page is not clipped by default; my harness pictures showed 100%. What is still true: nothing collapses below about 1100 px wide, so at 900 px the two panels leave a narrow canvas. | real window at 1280x800; `n-narrow` capture | Auto-collapse the left panel below about 1100 px, and show the right panel only when something is selected below about 950 px. |
| 3.3 | M | Floating "100%" label at the top-left of the canvas repeats the status bar's "100%" and the slider; it also collides with the Units and About windows. | all captures | Remove the overlay label. Show zoom only in the status bar. Add "Fit width" and "Fit page" buttons beside the slider (they exist on the View tab only). |
| 3.4 | M | The ribbon band (`raised`, #3E3E3E) is the brightest large area on screen and competes with the page. The Home page shows it fully greyed out, 100 px of nothing. | `1-start`, `h-home-empty` | Hide the ribbon on the Home page (keep the tab row), or show a one-row ribbon of File actions. Consider `surface` for the band if the house style allows; at least tone the borders down. |
| 3.5 | M | Naming overlaps: ribbon tab "Home", document tab "Home", and the Home page. Ribbon "Window" group says Navigation and Properties; the panels' own tabs say Pages / Find / Functions and Element / Worksheet / Problems. | `r-tab-5-view`, panels | Rename the ribbon tab (Edit or Worksheet). Name the ribbon buttons after the panels ("Left panel", "Right panel") or after the tabs. |
| 3.6 | M | Problems have five entry points: status bar count, right-panel tab, Run checks, Next/Previous, the Warnings toggle on View; plus inline on the page. | `status.rs`, `defs.rs` | Keep inline marks and one list (the tab). Status bar count opens that tab. Fold Next/Previous into the tab (arrows or F8). Rename "Warnings" toggle to say what it shows (outline marks in Draft view). |

## 4. Ribbon and menus

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 4.1 | M | Insert versus Home is arbitrary: Math region and Text region sit on Home; Matrix, Range, Table, Plot, Picture, Area, Solve block, Program, Greek, Functions sit on Insert. | `r-tab-1-insert`, `1-start` | Put every "add a thing to the page" command on Insert (Math and Text first). Keep Home for clipboard, edit, find, calculate and check. |
| 4.2 | M | Disabled walls: with nothing selected the Format tab is entirely greyed, Draw's Order and Align are greyed, Greek letters is greyed outside the editor, Cut/Copy/Delete/Lock/Tag are greyed on Home. | `r-tab-3-format`, `r-tab-2-draw` | A tooltip on a disabled command saying what enables it ("Select a block"). For Format, consider moving text, number and border controls into the Element panel (where they apply) and dropping the tab, or showing it only with a selection. |
| 4.3 | M | The Element panel repeats ribbon commands: the shape panel has an ARRANGE block (Bring to front, Forward, Backward, To back, Lock, Delete) that is the Draw tab's Order group and the context menu. | `e-shape` | The panel holds settings of the element; commands stay in ribbon and context menu. Remove the button block. |
| 4.4 | M | Help tab: the group caption "Help" collides with the three-line label of "User guide", and User guide is permanently disabled. | `r-tab-6-help`; `HelpGuide` is unimplemented in `commands/id.rs` | Hide User guide until it exists. Give labels a max of two lines and keep the caption row clear. |
| 4.5 | L | Several ribbon icons do not say what they are: Matrix and Table share one icon, Range is a generic list, Solve block is a wrench, Program is a slider. | `r-tab-1-insert` | Distinct icons (matrix brackets, `a..b`, equation-solve, code braces). |
| 4.6 | L | Context menu prints raw key names: "Ctrl+Shift+CloseBracket", "Ctrl+OpenBracket"; the longest shortcuts touch the label with no gap. The Shortcuts window will show the same names. | `commands/keys.rs:118` `key_label`; `c-context-region` | Map keys to symbols (`[`, `]`, `,` `.`, `F9`), and reserve a minimum gap in menu rows. |
| 4.7 | L | The context menu opens over the very block it is about, and a block menu has no icons while the ribbon does. | `c-context-region` | Open to the right of the pointer with a small offset; add the same icons as the ribbon. The blank-page menu lacks Plot, Table, Picture and shapes. |
| 4.8 | L | Quick access has New, Open, Save, Undo, Redo only; no Export or Print. Not customisable. | `panels/title.rs` | Add Export as PDF; later, a customise menu. |
| 4.9 | L | File menu is good (icons, shortcuts, submenus, recent pane). Keep. The empty pane says "No recent worksheets", which is fine. | `d-appmenu` | None. |

## 5. Right panel (Element, Worksheet, Problems)

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 5.1 | H | Two form layouts in one panel: Shape and Math put the label on the left; Plot, Table and Picture put it above the field. Control widths differ everywhere. | `e-shape`, `e-plot`, `e-table`, `e-picture` | One `form_row` helper: label column about 40%, control fills the rest, label above only for multiline fields. Use it in every tab. Same helper for the Worksheet tab and dialogs. |
| 5.2 | H | Table editing in a 280 px panel does not work: 64 px cells truncate ("hea|d"), no Tab/Enter movement, rows and columns can only be added or removed at the end. The block itself is a grid, which is where editing belongs. | `e-table`; `table_window.rs:99-110` fixed 64 px widths (code) | Edit cells in place on the page (click a cell, Tab/Enter/arrows move, paste a range from the clipboard). Keep structure commands (insert row above/below, delete row, column type and unit) in the panel and a right-click menu on the grid. |
| 5.3 | M | Text fields have no visible boundary. Their well is `base` on `surface`, no border, no hover, no focus state. "Show in unit: automatic" reads as a label; the header and footer boxes read as dark bars. In the Units dialog one field has a border and the other does not. | `e-plot`, `3-worksheet-headers`, `d-units` | One field style: 1 px `border`, hover `border_strong`, 1.5 px focus ring, error border only when invalid. Already planned in the old note (point 2) and not yet done. |
| 5.4 | M | Checkboxes are almost invisible: "Match case", "Whole word", "Include the background when exporting". | `11-find-tab`, `2-worksheet` | Box outline in `border_strong`, filled `pressed` with a check when on; 16 px box with a 24 px hit area. |
| 5.5 | M | Obscure wording on a block with defaults: "RESULT: What is left at Worksheet follows the worksheet's setting." Values read "Worksheet (General)", "Worksheet (Automatic)". The reset button is disabled when there is nothing to reset. | `e-math` | "Notation: Same as worksheet (General)". Replace the sentence with a one-line caption. Hide the reset button until something differs. |
| 5.6 | M | "Show in unit" is free text with no hint of which units fit, yet the Units tab has a Result unit dropdown (disabled in the capture). Two controls for one setting. | `e-math`, `r-tab-4-units` | One control: a dropdown of compatible units for the result's dimension, with an "Other…" entry. |
| 5.7 | M | The Element tab for the most common block (math) offers only result format. Missing: show or hide the result, show units, tag/label, lock state. | `e-math` | A small "Display" section: result shown (on/off), equation only, decimals, unit. |
| 5.8 | M | Numeric fields have no unit or drag affordance: Corners "0.0", Width "1.5". Colour wells are tiny with an unlabeled chevron. | `e-shape` | Suffix the unit (`px`, `mm`), allow drag-to-adjust, bigger swatch (28 px) that opens the colour popup. |
| 5.9 | L | Multi-select says "No settings in common" with no count. | `e-multi` | "3 elements selected" with the shared actions (align, distribute, delete) and any setting they do share (colour, lock). |
| 5.10 | L | Worksheet tab: margins are one value for all sides; the field tokens `{page} {pages} {title}` are a heading line, with no insert menu or preview. Carried over from the old note (7.13). | `3-worksheet-headers` | Per-side margins with a link toggle; token insert menu; a thin preview strip. |
| 5.11 | L | Secondary text in panels (and the Home tips) has tight line spacing, so two-line captions look cramped. | `e-math`, `h-home-empty` | Line height of about 1.3 for `SMALL` text. |

Problems tab: the wording is clear and the block-then-message layout works. See 6.4 for how the list is fed.

## 6. Page, editing and feedback

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 6.1 | H | A blank worksheet shows an empty grid and a faint crosshair; nothing says "click and type". The Home tips say it, then are out of sight. | `b-blank` | Ghost text at the insertion point ("Type an expression, or Ctrl+T for text"), gone after the first block. Optional: first-run tip chip. |
| 6.2 | H | One mistake is reported four times. An unknown `sq` in F gives an error on F, on σ, on σ's result, and in the plot, four red messages on the page and four Problems rows. | `x-edit-complete`, `x-errors-panel` | Report the root cause once. Dependents show a muted "waiting on F" chip, not another error, and the Problems list groups them under the root. |
| 6.3 | M | Three icons for errors: ⚠ in red on the page, ✕ in the Problems list and status bar. Red text on the page is dark red; the panel's is pale. | same | One icon per severity: error = ✕ or filled circle, warning = ⚠. Same icon on page, panel and status bar. |
| 6.4 | M | Counts can disagree. In one capture the status bar said "4 errors" and the tab "Problems 4" while the list below had 7 rows; with automatic calculation off the list reads the live sheet and the counts read the last calculation. Verify in the real app. | `x-errors-panel`, `x-stale`; `app/state.rs:325` | Feed the counts and the list from the same source and say "as of last calculation" when stale. |
| 6.5 | M | A definition shows no value: `A := b²` renders only as `A := b²`. To see A the user writes a second line. Many engineers expect `A := b² = 10 000 mm²`. | `1-start` | A per-block and a worksheet "show result on definitions" option, on in templates. |
| 6.6 | M | Autocomplete is a single tooltip: "sqrt sqrt(x) — Principal square root…" (name twice). Only one candidate appeared; I did not verify several. No variable or unit candidates seen. | `x-edit-complete` | A list of up to 6 candidates with arrows and Tab, offering functions, names defined on the sheet, and units; show the name once with the signature. |
| 6.7 | M | The editor has no palette: Greek letters and symbols are reachable only through a ribbon flyout that is disabled until editing starts. | `r-tab-1-insert` | A small math palette in the Element tab or near the block while editing (Greek, operators, fraction/root/power templates). |
| 6.8 | M | Draft view paints colour-coded relationships with no key: blue = selection, purple dashed = related blocks, teal = dependencies, orange = warning, yellow = find match. | `e-math`, `e-plot`, `34-problems-panel` | A one-line legend chip in the status bar while References is on, or tooltips on the outlines. |
| 6.9 | M | "Render" in the status bar is jargon and reads as an action, not a mode. | `status.rs:117-129`, `9-top-render` | A two-segment control "Draft | Print preview", mirrored on the View tab. |
| 6.10 | L | Selected and editing look the same (blue frame plus caret). | `e-math`, `x-edit-math` | A distinct edit state (thicker frame, faint fill), so it is clear when keystrokes go into the text. |
| 6.11 | L | The "Results are out of date" toast sits over the page top and is repeated by the status chip. | `x-stale` | Keep the status chip and one toast-style cue; let the toast dismiss itself, and do not cover the page. |
| 6.12 | L | "Calculated" is always on screen, on the Home page too. | `h-home-empty` | Show calculation state only while calculating, stale, or failed. |
| 6.13 | L | Pages: the off-screen block pills ("↓ r := p + q · p.4") are good; the dark strip between pages is darker than the base tone. | `13-page-gap` | Keep the pills. Use `base` for the gap. |

## 7. Left panel, dialogs and Home page

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 7.1 | H | Three dialog styles: Options and Shortcuts have a tall centred header, Units and About a small one, Matrix a small one with the title off-centre and the ✕ beside it. They open in different places (top-left over the canvas, centred, mid-page). | `d-options`, `d-units`, `d-about`, `d-matrix`, `d-shortcuts` | One `dialog_frame`: fixed header, left-aligned title, ✕ at right, centred over the window, Esc closes, Enter runs the default button. Dim the background for modal ones. |
| 7.2 | H | Functions list looks broken. Every signature is grey (it is disabled unless a math block is being edited), the summary below is brighter than the name, and the heading sentence is the first thing read. | `12-functions-tab`; `functions.rs:90` `add_enabled` | Signature in full text colour with the summary weak below it. Never disable: when no block is being edited, a click inserts a new math block at the insertion point, or copies. |
| 7.3 | M | Units dialog: fields misaligned, small fixed window, built-in units collapsed. | `d-units` | A table with search, a dimension filter, inline validation, and room to grow. |
| 7.4 | M | Shortcuts window is one flat list in binding order (New, Open, Save As, Save…), no groups, no search. | `d-shortcuts` | Group by area (File, Edit, View, Insert, Arrange), add a filter box. |
| 7.5 | M | Insert Matrix is a dialog with misaligned steppers. | `d-matrix` | A hover grid picker (rows × columns) in the Insert tab's flyout: one click, no dialog. |
| 7.6 | L | About: name, version, one line, licence. No build, no licence list (Inter, Lucide), no links, no "copy version". | `d-about` | Add them. |
| 7.7 | M | Home page: "An OCALC worksheet" (should be .ocalc, `home/start.rs:18`) and the subtitles clip at narrow widths. Tiles do not wrap. The page has Getting started but no examples gallery although four `examples/*.ocalc` exist. | `h-home-narrow` | Fix the text; wrap or ellipsise subtitles with a tooltip; list examples as cards under Start. |
| 7.8 | L | Options dialog works well (left rail, descriptions, Restore defaults, note that changes apply at once). Keep. | `d-options` | None. |

## 8. Accessibility, keyboard and robustness

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 8.1 | M | Document tabs have no overflow: no scroll, shrink or list-all button; a dozen worksheets run off the window. (code) | `panels/doc_tabs.rs` (no `ScrollArea`) | Shrink tabs to a minimum width, then scroll with a list-all button; middle-click closes. |
| 8.2 | M | No accessible names: no AccessKit `widget_info` anywhere. (code) | `grep` finds none | Add names for custom-painted controls (swatches, tabs, ribbon buttons, regions). |
| 8.3 | M | Targets are small: tab close 16 px, resize handles 8 px, ribbon small buttons 22 px. | `doc_tabs.rs:50`; old note 7.16 | Grow hit areas towards 24 px without changing the drawing. |
| 8.4 | L | No shortcut for Export, switching worksheets (Ctrl+Tab, Ctrl+PgUp/PgDn), the two panels, or Insert Plot/Table. | `commands/keys.rs` | Add them and list them in the Shortcuts window. |
| 8.5 | L | Focus rings are patchy on custom controls (old note 7.18). | not re-verified | Audit every custom control against the house style's 2 px ring. |

## 9. What the previous note got done, and what is left

Shipped since `UI_REVIEW_FINDINGS.md` (see `git log`): neutral selection colours (PR #4), right-click menus, Select all, Duplicate, F2/Enter to edit, Tab to cycle selection, arrow-key nudge, move/grab cursors, stale-result warning and export confirmation, status-bar notes and error counts, Properties panel replacing the covering windows (and so the dialogs-to-ribbon plan), Home page redesign with thumbnails and pinning, resizable utility windows, Options as dropdowns, text blocks with width handles.

Still open from it: the shared field style (5.3), per-side margins and token menu (5.10), hit targets (8.3), focus rings (8.5), ghost text on a blank sheet (6.1), doc tab overflow (8.1), and Table editing (5.2). The grid-anchor item (point 4 there) was not re-checked here.

## 10. Suggested order of work

1. **Quick wins (small, visible, low risk):** key names in menus (4.6), the Help caption overlap and hidden User guide (4.4), the OCALC typo (7.7), remove the floating zoom label (3.3), checkbox and field styling (5.3, 5.4), Functions list (7.2), one error icon (6.3), "Render" naming (6.9), muted line spacing (5.11).
2. **One dialog frame and one form row** (7.1, 5.1): it removes the biggest consistency gaps and the next items build on it.
3. **Responsive shell:** fit-width on open, auto-collapse panels, collapsible ribbon, hide the ribbon on Home (3.1, 3.2, 3.4), tab overflow (8.1).
4. **Errors and guidance:** group cascading errors, one source for counts, ghost hint on blank sheets, a legend for Draft view marks (6.1, 6.2, 6.4, 6.8).
5. **Ribbon structure:** Insert versus Home, naming of panels, trimming the Format tab, no repeated commands in the panel (3.5, 4.1-4.3).
6. **Editor and table:** autocomplete list, math palette, definition results, on-canvas table editing (6.5-6.7, 5.2). The largest items; each deserves its own design note in `docs/EDITOR.md`.
7. **Accessibility and shortcuts** (8.2-8.5) alongside the above.

## 11. Questions for James

- Ribbon: is a collapsible ribbon enough, or is a leaner ribbon (fewer, larger groups, contextual tabs for Format) wanted?
- Should the right panel start closed and open when something is selected, rather than open on "No element selected"?
- Definitions with a result (6.5): on by default for new worksheets, or per block only?
- Table editing: on the page (my recommendation), or a larger editor window?
- Is the "Draft / Print preview" renaming acceptable across the sibling apps, or must "Render" stay for family consistency?

# UI/UX review findings (temporary)

Status: temporary working note (screenshots reviewed: OpenDraft home page, and a text region in edit). Delete or fold into SPEC / TECH_DEBT once the work is done.
Scope: findings only. No code has been changed. Paths are under `crates/opencalc-app/src/`.
Contents: points 1-6 are the requested items; section 7 is a wider UX review of the rest of the app (code reading only, not run); section 8 removes surplus red and moves Page setup to dropdowns; then one combined order of work and the open questions.
Decision: red stays for the logo and the Home page primary tile only (as OpenDraft uses teal there). Selected buttons, selected rows, focus and hover move to neutral greys (section 8).

## Root cause shared by points 1 and 2: red is the accent

`theme.rs:98` sets `accent` to `#C62828` (red, "to tell OpenCalc from OpenDraft"). `theme.rs:206` also makes it `visuals.selection.bg_fill`, so egui paints every selected button, text-selection highlight and focused slider in red. The accent is used as the selection, focus, hover, caret and primary-action colour all at once, so it has no single meaning, and on swatches a red ring can vanish against a red swatch.

Suggested fix: keep the red brand accent for the logo and primary buttons only. Add a neutral `selection` token to `Theme` (a high-contrast blue or the `text` colour; the contrast tests in `theme.rs` cover new tokens). Then switch the selection and focus uses below to it.

## 1. Colour selection feedback

- Swatch grid: `panels/colour_picker.rs:106-111`, a 2 px `theme.accent` ring around the selected swatch.
- Action rows ("Automatic", "No fill"): `panels/colour_picker.rs:160-165`, a 1.5 px accent border. Their hover fill is `accent_hover` (`:158`, `:201`), a solid red wash that is heavy for a hover.
- Text colour swatches: `panels/text_window.rs:~75-90` draw no selected state at all.
- Shape fill/outline previews: `panels/shape_controls.rs:120` derive from `theme.accent`.

Plan:
- Replace the ring with a two-tone ring (an inner `base` or white line and an outer `selection` line). A single colour can disappear against a swatch of the same hue.
- Add a small checkmark on the selected swatch, with its colour picked by the swatch luminance. This also helps colour-blind users, since the ring is no longer the only cue.
- Use `raised_high` for row hover instead of `accent_hover`.
- Add the selected state to the text window swatches.

## 2. Text input redesign

The screenshot (a text region being edited) shows a dark, filled box with rounded corners on the white page, with the red selection frame sitting offset around its top and sides. Cause: `canvas/overlay.rs:44-91` edits a text region with a stock `TextEdit::multiline` under the window's dark visuals. It gets the window fill (`extreme_bg_color = base`, `#252525`) and egui's frame and margin. The editor box is also larger than the region rect (`screen.height().max(40 * zoom)`), so the red frame from `chrome.rs:21` does not line up with it. Compare `unit_slot.rs:179-190`, which already does it right: transparent `extreme_bg_color`, `.frame(false)`, zero margin, paper text colour.

Fix for this case: edit text in place on the paper. Scope the visuals as `unit_slot.rs` does (transparent well, soft selection fill, `env.paper.text` colour, `.frame(false)`, zero margin), size the box to the region, and show one thin `selection`-coloured frame while editing. No dark box.

What the code shows:
- Canvas math, text and unit-slot editing: `canvas/unit_slot.rs:~168-180` outlines the slot in `theme.accent` (error switches to `theme.error`). `canvas/chrome.rs:21` outlines every selected non-resizable region (text and math regions) with a 1.5 px accent stroke. `canvas/editor.rs:302,311` use the accent for the selection wash and caret. These are the "painted red outline" boxes.
- Panel fields (Find, Label, Plot, Table, Page setup, Units, Picture) are stock `egui::TextEdit` with the global visuals. There is no frame, focus or hover styling of their own, and `extreme_bg_color = base` makes them sink into the window.
- Resizing: only `TextEdit::multiline` in `panels/picture_window.rs:76` and `canvas/overlay.rs:83` could take a drag handle. Text regions resize through `canvas/resize.rs` handles, but only `has_handles` kinds get them (`canvas/pointer.rs:45`), so text regions appear not to.

Plan:
1. Add a shared field style in one place (a `fields` helper in `theme.rs` or a new `panels/field.rs`). Rest state: `base` fill, 1 px `border`, 4 px radius. Hover: `border_strong`. Focus: 1.5 px `selection` border. Error: `error` border, only when a value is actually invalid. Use it for every panel `TextEdit`.
2. Change the selected-region frame in `chrome.rs:21` from red to the `selection` token (a thin line, with the grey-frame-and-round-grips style already used for shapes). Selection then means one thing everywhere.
3. Give text regions the same eight handles as shapes. Check `pointer::has_handles` and `resizable` for `RegionKind::Text`. Resize changes width and text reflows. Height follows the content unless the region is fixed.
4. Multiline panel fields: wrap in `ScrollArea` and expose a bottom-right drag grip (egui has none for `TextEdit`, so paint one and drive `desired_rows`).
5. Text selection highlight: `selection.bg_fill` with alpha, as `unit_slot.rs:184` already does at 0.3.

## 3. Dialogs to ribbon context tabs

Inventory of `egui::Window` uses (all `.collapsible(false)`, mostly `.resizable(false)`):

| Window | File | Kind |
|---|---|---|
| Plot, Table, Picture, Text, Label | `panels/{plot,table,picture,text}_window.rs`, `label.rs` | Selection-bound property panels. `fixed_pos` top right, `fixed_size`: not movable, not resizable. These are the real candidates. |
| Colours | `panels/colour_picker/dialog.rs:64` | Modal-ish dialog, centred. |
| Page setup, Options, Units, Insert Matrix, Find, Labels, Check Worksheet, Plot view, Keyboard shortcuts, About | `panels/*.rs` | Document or app level. Not tied to a selection. |

The ribbon already has the mechanism: `ribbon::Context` (`ribbon/mod.rs:~58`) has only `Shape`. `contexts()` in `panels/shape_controls.rs:33` decides which tabs show, and `ribbon/defs.rs:278` declares the "Shape Format" tab with `Column::Controls`. A `ControlHost` draws value-holding controls.

Plan:
1. Extend `Context` with `Plot`, `Table`, `Picture`, `Text` (and `Label` if it stays selection-bound). Extend `contexts()` the same way. The selection helpers (`selected_plot`, `text_target`, and so on) already exist.
2. Add a ribbon tab per context in `ribbon/defs.rs`, with panels split by task. For example, Plot: Data (title, x values), Series, Axes, Grid and legend. Add `Control::Plot(..)` and so on, with a host per kind.
3. Move each window's body into a `ControlHost` that draws into a ribbon panel. Reuse the field style from point 2.
4. Long forms (plot series lists, table cell editing) do not fit a 66 px ribbon body. Use a flyout (`ribbon/flyout.rs` exists) for series, or keep a dockable side panel for those.
5. Delete the corresponding `Window::new` calls and `frame.rs:117-129` registrations. Keep the existing `focus`-the-tab behaviour (`ribbon/show.rs:112`) so selecting a plot jumps to its tab.
6. Keep Page setup, Options, Units, Find and the rest as windows for now. Make them movable and resizable meanwhile: drop the `.resizable(false)` and `fixed_*` calls and set `default_size` / `min_size`. This answers the "static" complaint cheaply. Better still, move Page setup into the Layout ribbon tab.
7. Colours: turn it into an anchored popup under its button, not a centred window (as in `colour_picker.rs`).

Risk: this is the largest item. Do it per kind, Plot first (the biggest window), and update `docs/RIBBON_MAP.md` and the `ribbon/defs.rs` tests (`panel_titles`, tab counts) as each lands.

## 4. Grid snap and margin alignment

Findings (confirms the hypothesis):
- The grid is drawn from the page origin: `canvas/mod.rs:212-214` passes `origin` (page 0 top left, doc `(0, 0)`) to `grid::grid`, which builds lines at `origin + view.offset + k * step` (`canvas/grid.rs:26-50`). Snapping uses the same absolute frame: `canvas/view.rs:69` is `round(p / g) * g`, with no margin term. Callers: `drag.rs`, `grip.rs`, `hit.rs`, `chrome.rs:81`, `sheet.rs`.
- Steps are 6/12/24 units (inch fractions, 96 per inch) or 2/5 mm (`settings.rs:80-87`). The default margin is 20 mm = 75.59 units (`core document/page.rs`, `UNITS_PER_MM`). 75.59 / 12 = 6.30, so the margin edge falls between grid lines for every inch grid. For the mm grids it is aligned only while the margin is a multiple of 2 or 5 mm, and not when the user sets 12 mm with a 5 mm grid.
- Pages stack at `k * (h + GAP)` with `GAP = 24` (`canvas/page.rs:18-27`). An A4 page is 1122.5 units high, so page 2's top is not a multiple of any step. The grid is one continuous lattice, so it is out of phase with page 2's margin as well.
- `sheet.rs` already works around it with `ceil_snap` (`:44`, `:62`, `:96`), which rounds the first insertion point inward. It is a patch, not a fix: dragged regions can still sit half a cell outside the margin box.

Plan:
1. Add a function `grid_origin(page, k) -> Pos2` returning the top-left of page `k`'s margin box (`margin_box(page_rect(setup, k), margin).min`, which `canvas/page.rs:188` already computes). Use per-page origins in draft view too (the margin box is not drawn there, so keep (0, 0) or use the margin; pick one and document it).
2. Make drawing relative to it: `grid::grid` takes that origin and the page's screen rect (it already receives the per-page `screen` rect and clips to it).
3. Make snapping relative to it: `snap(p, g)` becomes `snap_to(p, g, origin_of_page_at(p))`. Choose the page by the pointer's y (`page::page_at` exists). Thread the `PageSetup` into `hit::drag_positions`, `grip`, `chrome::pen_*`, and `overlay` crosshair moves.
4. Remove `ceil_snap`; with the anchor correct, the first insertion point is just the margin box corner.
5. Handle regions that straddle the GAP: snap against the page that holds the region's top-left.
6. Add tests. A snapped point's offset from the margin corner is a multiple of the step for every grid and margin and for pages 0 and 1. The drawn grid line lands on the margin edge. Existing `snap` test (`view.rs:158`) stays valid for the pure function.
7. Existing files: positions are stored in absolute doc units, so old regions will be off-grid relative to the new anchor. That is acceptable (no backwards-compat requirement, memory note), and nothing is moved on load.

## 5. Arrow keys do not move selected elements

Findings:
- `grep Key::Arrow` finds no selection nudge. Arrow handling exists in `canvas/overlay.rs:203` (`move_crosshair`), the text editors, and menus.
- Worse, `move_crosshair` runs whenever nothing is being edited and no widget wants the keyboard (`canvas/mod.rs:258-262`). It does `st.selection.clear()` (`overlay.rs:216`), so an arrow press with regions selected deselects them and moves the insertion crosshair. This is the conflict to resolve.
- Moves go through `Edit::MoveRegions` (core `edit/mod.rs:33`), already used by drag (`pointer/drag.rs:154`) and arrange (`app/arranging.rs:126`), so undo and recalc behaviour come for free.

Plan:
1. In `canvas/mod.rs`, before `move_crosshair`: if `!st.selection.is_empty() && st.editing.is_none() && !ctx.wants_keyboard_input()`, handle arrows as a nudge and skip the crosshair move. With an empty selection, keep the current crosshair behaviour.
2. Step: one grid step when snap is on, else 1 doc unit. Shift = 5x (or 10x); Alt = 1 doc unit (matches Alt disabling snap in `chrome.rs:81`). Ctrl is left free for existing shortcuts.
3. Write a pure function `nudge(origins, dir, step) -> Vec<(RegionId, Point)>`, the same shape as `hit::drag_positions`, testable without a window. Skip locked regions (`Region.locked`), clamp x and y at 0 like the crosshair does, and emit one `CanvasCmd::Edit(Edit::MoveRegions)` per keypress.
4. Undo: seal after a key release, or coalesce repeats so holding an arrow is one undo step (`CanvasCmd::Seal` exists; see how drag seals).
5. With snap on, the first press should land on the next grid line from the current position, not add a step to an off-grid position (use the anchored `snap_to` from point 4).
6. Keep keyboard focus on the canvas after the nudge. Add an entry to `panels/shortcuts.rs`.

## 6. Home page

Current state (`panels/home.rs`, 57 lines): logo, title, tagline, one row of four plain buttons (New, From template, Open, Example), then a "Recent" list of `ui.link` names with the folder underneath. No cards, thumbnails, columns, sections or width limit.

Reference: the OpenDraft screenshot, backed by `../OpenDraft/crates/opendraft-app/src/app/home_page.rs` plus `home_page/` (about 1,900 lines). What the screenshot shows, top to bottom:
- Header: product name in large type, a weak line with the version and build, and a weak hint line ("Drop a .odraft ... file on the window to open it").
- START: small caps section label, then three equal action tiles in a row. The primary tile (New) is filled with the app accent (green there) and has an icon, a title and a one-line subtitle. The others (Open, From template with a dropdown chevron) are `raised` tiles of the same shape.
- RECENT: section label with, at the right, a "Clear unpinned" pill button and a grid/list view toggle. Below, a grid of cards: a preview area on top (thumbnail, or a placeholder with the format and "Missing"), a format badge top left (DXF, DWG, ODX), then name, folder, "29 days ago, 1.7 MB" and, bottom right, a pin button and a "..." menu. Missing files are greyed.
- Right side column from about 900 px wide: UPDATES card, and a WHAT'S NEW card with bullets and "View release notes" / "Dismiss" pills.
- Everything sits on `base`, the cards are `surface`/`raised` with a 1 px border and 4-6 px radius.
Code structure: `layout.rs` (pure width function, 720 px single column, or main plus 280-320 px side column from 900 px, with tests), `start.rs`, `recent.rs`, `cards.rs`, `controls.rs`, `recovery.rs`, `updates.rs`, `news.rs`.

Plan (scale to OpenCalc's smaller feature set; keep the family consistent per CLAUDE.md):
1. Add `panels/home/` with `layout.rs` (copy the pure layout function and its tests), `start.rs`, `recent.rs`. Keep `home.rs` as the entry point.
2. Sections: Start (New, From template, Open, Example as large icon tiles using `icons.rs`), Recent (rows with name, folder, modified time, and a hover menu: Open, Show in folder, Forget), and a side column for Recovery (this app already has `app/recovery.rs` and `pending_recovery`), with room for a tip or what's-new card later.
3. Recent thumbnails: only if cheap. `export/raster.rs` can render a page; otherwise use a placeholder tile with the file-type glyph. Treat thumbnails as a later step and record it in `TECH_DEBT.md`.
4. Pull shared widgets (section header, card frame, icon button) from `opendraft_ui` if that crate can be depended on without breaking the layering in `ARCHITECTURE.md` (it is a sibling app, so probably not). More likely: copy them into an `opencalc-ui` crate per the naming rules (`-ui` is widgets only), and flag the duplication for the family-consistency rule.
5. Use the theme tokens only (rule: no widget hard-codes a colour). Keep the red accent to the logo and primary action.
6. Tests: layout widths as in OpenDraft; a smoke test that the page builds with and without recent files (see `smoke/files.rs`).

OpenCalc's primary tile would use the red accent (it is the logo colour and the brand colour; that is accepted).

## 7. Wider UX review (rest of the app)

Method: code reading only. I did not run the app, so each item is a likely problem to confirm by hand. Red-as-warning was excluded as asked. Severity: H = blocks or surprises users, M = friction, L = polish.

### Interaction model

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 7.1 | H | No right-click context menus anywhere. Every object action (cut, copy, delete, label, arrange, format) is only in the ribbon or a shortcut. | `grep context_menu` finds none | Add a canvas context menu per region and for blank page (Paste, Insert here), built from the same command registry. |
| 7.2 | H | No Select All, no Escape to deselect, no Duplicate (Ctrl+D), no Tab to cycle regions on the canvas. The binding table has none of them. | `commands/keys.rs:40-70`; Ctrl+A exists only inside the text editor (`editor/keys.rs:72`) | Add select-all and duplicate commands, Escape clears the selection, Tab / Shift+Tab step through regions. |
| 7.3 | M | An arrow press with a selection deselects it (point 5), and typing on a selected region does nothing unless the user first double-clicks. The two models (crosshair insertion point, region selection) compete. | `overlay.rs:203-217`, `pointer.rs:216-226` | Define one rule: selection wins over the crosshair. Enter or F2 on a selected region starts editing it. |
| 7.4 | M | The Functions panel tells users to "double-click a math region" to insert a function, while the page itself works by click-and-type. Two different mental models on one screen. | `panels/functions.rs:69-73` | Let a click insert at the crosshair or into the last-edited region, and say so. |
| 7.5 | M | Hover gives only a pointing hand over regions; there is no move cursor, so users cannot tell a region is draggable. Resize cursors exist. | `pointer.rs:148-153` | Show a move cursor over a selected region body and a grab cursor while dragging. |
| 7.6 | M | No Ctrl+Tab / Ctrl+PageUp/Down to switch worksheets, and no export shortcut. Ctrl+Shift+A for "insert area" is unusual. | `keys.rs` | Add tab switching and export shortcuts; list them in the Shortcuts window. |

### Feedback and state

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 7.7 | M | Nothing confirms a save, export or copy. There is no toast or status message; the only change is the dirty dot leaving the tab. | no toast or notice code found | A short-lived status-bar message ("Saved", "Exported to ...") with an "Open folder" action. |
| 7.8 | M | The status bar reads "Manual: results out of date (Ctrl+F9 to calculate)" as small grey text. A stale result on a printed engineering sheet is a correctness hazard. | `app/state.rs:263-274`, `panels/status.rs:25-30` | Make stale state conspicuous: a warning-coloured chip, a badge on affected results, and a banner or confirm on PDF/PNG export. |
| 7.9 | M | Errors are shown only inside each region. Users must run Check Worksheet to see them all, and that is a separate floating window. | `status.rs` header comment; `panels/check.rs` | Show an error count in the status bar (click to open the list). |
| 7.10 | L | A brand-new blank worksheet has no hint. Click-and-type is not discoverable. | `canvas/mod.rs` paints only the zoom percentage | Faint ghost text at the crosshair on an empty sheet ("Type an expression, or press Ctrl+T for text"), hidden after the first region. |

### Layout and windows

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 7.11 | H | The Plot, Table, Picture and Text windows sit at a fixed spot at the top right of the canvas and cover page content, with no way to move them. The Table window is offset 364 px so it covers even more. | `plot_window.rs:36-42`, `table_window.rs:33-38`, `text_window.rs:23-28` | Point 3 (ribbon tabs). Until then, remove `fixed_pos` so they can be dragged, or dock them as a side panel that shrinks the canvas instead of overlapping it. |
| 7.12 | M | Most utility windows (Page setup, Options, Units, Label, Matrix, Find, About) are `.resizable(false)`. Units is the worst: its list is capped at 160 px with a 380 px width. | `panels/*.rs` | Allow resize with `min_size`; let lists fill the height. |
| 7.13 | M | Page setup has one margin number for all four sides. The header/footer boxes are three 110 px fields whose token syntax (`{page} {pages} {title}`) is only a heading, with no insert menu or preview. | `page_setup.rs:46-70` and the headers section | Per-side margins with a link toggle, a token insert menu, and a small preview strip. |
| 7.14 | M | Many tabs overflow: document tabs are laid out in a plain `horizontal` with no scrolling or shrinking, so a dozen worksheets run off the window. The ribbon has a fixed height and no overflow or collapse; minimum window width is 900 px. | `frame.rs:76-90`, `doc_tabs.rs:31-79`, `main.rs:28-50` | Scrollable tab strip with a "list all tabs" button; a ribbon collapse (double-click a tab) to give the canvas more room. |
| 7.15 | L | The Table editor is a grid of 64 px text boxes. No Tab/Enter navigation between cells, no paste of a range, and rows can only be added or removed at the end. | `table_window.rs:34-140` | Cell navigation with Tab/Enter/arrows, range paste, insert and delete rows and columns at the cursor. |

### Controls and accessibility

| # | Sev | Finding | Evidence | Suggested change |
|---|---|---|---|---|
| 7.16 | M | Targets are small: 8 px resize handles, 16 px tab close buttons, 20 px text-colour swatches, 22 px small ribbon buttons. | `pointer.rs:35`, `doc_tabs.rs:50`, `text_window.rs`, `theme.rs:175` | Grow the hit area (not the drawing) toward 24 px; handles to a 12 px hit square. |
| 7.17 | M | Interface text is 10.5-12.5 px (body 12.5, small 11, ribbon 10.5-11.5). There is a UI scale option, but the defaults are small for a document-heavy tool. | `theme.rs:181-188` | Raise body to 13-14 and the floor to 11.5; recheck contrast. |
| 7.18 | M | Focus handling is patchy: only some custom widgets call `focus_ring` (`theme.rs:284`); swatches and canvas regions paint none, and the canvas is not reachable by Tab. | `grep focus_ring` | Give every custom control focus handling. eframe supports AccessKit, so add accessible names too. |
| 7.19 | L | Dialog buttons force a pointing-hand cursor on hover; nothing else in the app does, so it is inconsistent. | `dialogs.rs:102` | Pick one convention (arrow for buttons, per desktop norms) and apply it everywhere. |

### What is already good (keep)

- One command registry drives menus, ribbon, tooltips and shortcuts, so labels and shortcuts cannot drift.
- Undo grouping: edits seal when a field loses focus, so one entry is one undo step.
- The unsaved-changes dialog follows the Windows convention, with the primary action first.
- Dialogs open with `default_pos`, not `anchor`, so they can be dragged.

## 8. Remove surplus red; Page setup dropdowns

Added after review of the Page setup screenshot. Decision: red stays for the logo and for the primary "New" tile on the Home page (as OpenDraft uses teal). It is removed from selected buttons, selected rows and other chrome, and replaced by neutral greys.

### 8.1 Where the red comes from

One line does most of it: `theme.rs:206` sets `visuals.selection.bg_fill = theme.accent`. Every egui widget that shows a "selected" state reads that colour, which is why the screenshot shows red on A4, Portrait, Plain and White. The same applies wherever `selectable_label`, `selectable_value` or `Button::selected` is used:

| Where | Evidence |
|---|---|
| Page setup: paper, orientation, background pattern, paper colour | `panels/page_setup.rs:43,55,187,200` |
| Options: theme choice and `choice()` button rows | `panels/options/sections.rs:24`, `panels/options.rs:245` |
| Every drop-down list's highlighted row (`ComboBox`) | `options.rs:262-267`, `plot_window.rs:101-106`, `shape_controls.rs:107-194` |
| Autocomplete popup's current row | `canvas/editor/popup.rs:30` |
| Text window B / I / U on-state | `panels/text_window.rs:51` |
| Text selection highlight (same `bg_fill`) | `theme.rs:206` |

Red painted by hand, outside egui's selection colour:

| Where | Evidence | Change |
|---|---|---|
| Selected rows in the colour picker | `panels/colour_picker.rs:106-111`, `:160-165`, hover `:158,201` | Lighter grey, as requested: `raised_high` fill and a `border_strong` outline. No red. |
| Current-section bar in the File menu and Options (3 px bar) | `panels/app_menu.rs:514-517`, `panels/options.rs:181` | Keep the grey `raised` fill; bar in `text_weak`, or drop it. |
| Primary button in dialogs (Save, Restore, OK) filled red | `panels/dialogs.rs:96` | Neutral raised fill with bold text; the default action is shown by weight and the focus ring. |
| Status-bar hint while drawing a shape | `panels/status.rs:36` | `text_weak` or `text`. |
| Focus ring and caret use `accent_text` (pale red) | `theme.rs:288`, `canvas/editor.rs:311` | The new neutral `selection` token. |
| Canvas selection frame, crosshair, guides, marquee | `canvas/chrome.rs:21`, `overlay.rs:160,270`, `canvas/mod.rs:287` | Covered by points 1 and 2; same token. |

### 8.2 Plan

1. In `theme::apply`, change `selection.bg_fill` from the accent to a neutral grey (`raised_high` or `pressed` in each palette) and give `selection.stroke` a 1 px `border_strong`, so a selected row differs from a hovered one. This one change fixes every row in the first table.
2. Caveat: egui uses the same colour for the text-selection highlight. Neutral grey on the dark `base` is low contrast for that, though the canvas editors already override it (`unit_slot.rs:184`). Option (a): accept a mid-grey with at least 3:1 against `surface`. Option (b): keep a separate blue-grey token for text highlight and style selected rows with a small `selected_row` helper. Try (a) first, since it is one line; move to (b) only if the highlight reads badly.
3. Add the neutral tokens to `Theme` and extend the contrast tests in `theme.rs` (text on the selection fill needs 4.5:1).
4. Replace the hand-painted red in the second table with the same tokens, through shared helpers, so one place decides what "selected" looks like.
5. Restyle the dialog primary button as neutral.
6. Home page: the primary tile keeps a coloured fill (red for OpenCalc). Give it its own token (`brand` or `primary`) so it is clearly not the selection colour.
7. Update tests that assert on `accent` (`grep accent` in `smoke/` and `theme.rs`).

### 8.3 Page setup: dropdowns, not button rows

Findings from the screenshot:
- Paper (A4, Letter), Orientation (Portrait, Landscape), Background pattern (Plain, Grid, Lines, Dots) and Paper colour (White, Cream, Grey, Blue) are four rows of toggle buttons, with the selected one filled red. That is noisy for four single-choice settings and grows badly as options are added.
- Small all-caps headings sit above each row instead of beside the control, which wastes height.
- Margin is one value for all sides.
- The header/footer token help (`{page} {pages} {title}`) is squeezed into a heading line.
- The window cannot be resized (see 7.12).

Proposed layout (label left, control right, one row each):

```
Page setup
  Paper size      [ A4        v ]
  Orientation     [ Portrait  v ]
  Margins         [ 20 mm ]
  Background      [ Plain     v ]
  Paper colour    [ White     v ]
  [ ] Include the background when exporting
  Header and footer          (insert: [ Page number v ])
    Header   [ left ] [ centre ] [ right ]
    Footer   [ left ] [ centre ] [ right ]
  [ ] Different first page
```

Steps:
1. Reuse the existing `combo()` helper in `panels/options.rs:253`. It takes `(value, label)` pairs and uses `selectable_value`. Move it to a shared `panels/controls.rs` so Page setup, Plot, Shape and Options all use one.
2. Lay the rows out in a two-column `egui::Grid` (label, control) so labels line up and the window gets shorter.
3. The commands (`CommandId::PagePaper`, `PageLandscape`, and the `Edit::SetPageSetup` edits for background and tint) stay as they are; only the widget changes. Each combo needs a stable `id_salt`.
4. Put a small swatch in the Paper colour list rows and a pattern preview in the Background rows, so the choice is visible and not only a word.
5. Two paper sizes still suit a dropdown: more sizes (A3, Legal) can be added later without redesigning the control.
6. Apply the same rule to the other button rows: use a dropdown for more than three choices (Options at `options.rs:245`, `sections.rs:24`); keep a two-way toggle as buttons.
7. Smoke tests that click these buttons by label will need to open the dropdown first.

## Combined order of work

1. Neutral selection colours and removal of surplus red (8.1-8.2, with points 1 and 2), plus the text-region editor fix. Small and very visible.
1b. Page setup as dropdowns (8.3), with the shared `combo` helper.
2. Grid anchor (point 4). Self-contained; snapped nudging depends on it.
3. Selection rules and keyboard (point 5 with 7.2 and 7.3): nudge, Select All, Escape, Duplicate, Enter/F2 to edit, selection wins over the crosshair.
4. Right-click context menus (7.1) and the move cursor (7.5), built from the command registry.
5. Stale-result badge and export warning (7.8), then save/export feedback and the error count (7.7, 7.9). 7.8 is a correctness risk, so it can move up if preferred.
6. Shared field style and text-region handles (rest of point 2).
7. Home page (point 6).
8. Dialogs to ribbon tabs (point 3 with 7.11), Plot first; the largest item, best done after step 6.
9. Overflow, hit targets, text size and focus (7.14, 7.16-7.18).
10. The remaining low-severity items.

## Open questions

- What colour should "selection" be: blue (conventional) or a neutral light ring? Red stays only on the logo and the Home page tile. Note section 8 now leans to a neutral grey for rows and buttons, so this applies mainly to focus rings, the caret and the canvas selection frame.
- Nudge step: one grid step, or 1 unit with Shift for a grid step? (Draft: grid step, Shift = 5x, Alt = 1 unit.)
- Dialogs: should Page setup and Options become ribbon tabs too, or just movable windows?
- Home page: are recent-file thumbnails wanted now, or is a clean list/card layout enough?
- Right-click menus: which actions go in the region menu (suggest Cut, Copy, Paste, Delete, Duplicate, Label, Arrange)?
- Stale results: a warning on export only, or block export until recalculated?

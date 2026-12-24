# UI structure: which surface holds what

Status: **agreed 2026-11-16 (ribbon first); replaces the 2026-11-14 design**, which put every
setting of a selected block in a right-hand Properties panel. That split one task across the
ribbon, the panel and gestures on the page, and the panel changed meaning with the selection
while its tab did not. Applies to OpenCalc only; the shared look in `HOUSE_STYLE.md` still
applies. The ribbon's tabs and groups are listed in `RIBBON_MAP.md`.

## 1. The model in one paragraph

**Select something, then look at the ribbon.** The ribbon holds every command and every
setting. When a block is selected, a tab named after it appears at the end of the tab row and
the ribbon switches to it; it holds everything that block has (a text block's font and
alignment, a plot's series and axes). The page is where you work directly: click to select,
drag to move or resize, double-click to type in place. Every gesture on the page has a ribbon
command that does the same, so nothing is reachable by gesture only. The side panes are for
looking things up, never for settings: the left pane to move around the worksheet, the right
pane to see what is wrong with it.

## 2. The surfaces

| Surface | Holds | Never holds |
|---|---|---|
| **Ribbon**, ordinary tabs | Commands and settings by task: Home, Insert, Draw, Calculate, Page, View, Help | Lists to browse |
| **Ribbon**, contextual tab | Every setting of the selected kind of block (Math, Text, Shape, Plot, Table, Picture, Data box), and Master while a page master is edited | Settings of other things |
| **Page** | Direct work: select, move, resize, type in place (math, text, table cells, data boxes), double-click master content to edit its master, the right-click menu | Anything with no ribbon equivalent |
| **Left pane** (Navigate) | Pages (pictures, jump to a page), Find, Functions | Settings |
| **Right pane** (Problems) | What is wrong: the selected block's problems, then the worksheet's | Settings, commands other than "go to" |
| **Status bar** | State (page, calculated or stale, problem count) and view switches | Settings |
| **Dialogs** | A decision the app needs (unsaved changes, export anyway), app preferences (Options, Shortcuts, About), and forms that do not fit a row: Document data, Units, Insert matrix, Tag, the plot explorer | Settings of a selected block |
| **Popovers** | One quick choice anchored under its control: a colour, a list | |

## 3. Rules

1. **Ribbon first.** A setting is added to the ribbon. If it belongs to a kind of block, it goes
   on that kind's contextual tab; if it belongs to the worksheet, on Calculate or Page.
2. **One home per setting.** A setting has one control. A command may also appear in the
   right-click menu and on a contextual tab when the selection needs it close at hand (the
   draw-order commands on the Shape tab), but each command sits on one ordinary tab at most.
3. **The ribbon follows the selection.** Selecting a block switches to its tab. Clearing the
   selection goes back to the tab that was showing before. Picking a tab by hand is respected
   until the selection changes. A mixed selection with nothing in common has no tab.
4. **Contextual tabs look different**: accent-coloured title at the right end of the row, so it
   is plain they come and go with the selection.
5. **The page never has the only copy.** Double-click to edit has Enter and F2; double-click on
   master content has Page > Edit master; dragging a size has a number on the ribbon where the
   size matters (text block height, data box label width).
6. **Panes are for looking things up.** The left pane navigates; the right pane lists problems.
   Neither holds a setting, so neither changes meaning with the selection. The right pane is
   closed until asked for (the status bar's problem count, Run checks, View > Problems).
7. **No form in the ribbon.** A ribbon group holds at most three rows of small controls. A form
   (several named fields that belong together, such as the document data) is a dialog opened
   from a ribbon button.
8. **Windows that remain** are movable, close with Escape and with their close button, and use
   the one dialog frame (`widgets::dialog`).
9. **Esc** closes the topmost transient thing first: popover, then dialog, then in-place
   editing, then clears the selection (`HOUSE_STYLE.md`).

## 4. Gestures on the page

| Gesture | Does | Ribbon or key equivalent |
|---|---|---|
| Click a block | Select it; the ribbon shows its tab | Tab / Shift+Tab step through blocks |
| Click blank page, type | A new math block at the insertion point | Home > Math region |
| Double-click a block | Type in place (math, text, data box; a table cell) | Enter or F2 |
| Drag a block, drag a handle | Move, resize | Arrow keys nudge; sizes on the contextual tab |
| Double-click master content | Edit that page master | Page > Edit master |
| Right-click | The block's or the page's menu | The same commands on the ribbon |

## 5. What moved where (2026-11-16)

| Before | Now |
|---|---|
| Properties panel, Element tab (per kind) | That kind's contextual tab |
| Properties panel, Worksheet tab: paper, orientation, margins, background | Page tab |
| Worksheet tab: unit system, default notation and decimals | Calculate tab (the ribbon tab that was Units, then Worksheet) |
| Worksheet tab: document data form | Page > Document data (a dialog) |
| Properties panel, Problems tab | The right pane, which shows nothing else |
| Pages pane: master for this page, the list of masters | Page tab, Master group; the Master tab while one is edited |
| Format tab (bold, decimals, border) | The Text and Math tabs |
| Insert > Symbols (Greek letters, only usable while typing maths) | Math tab |
| Units > Result unit | Math tab |
| View > Page setup, pages | Page tab |
| Table cells typed in a panel grid | Typed in place on the page; structure on the Table tab |

## 6. Open points

| # | Question | Now |
|---|---|---|
| 1 | Should the ribbon also switch when a block is inserted from the ribbon? | Yes: inserting selects it, and rule 3 applies |
| 2 | Remember pane open state and widths between runs | Not built (nothing is persisted yet) |
| 3 | Collapse the ribbon to its tab row (double-click a tab) for small windows | Not built; see `UX_REVIEW.md` 3.1 |

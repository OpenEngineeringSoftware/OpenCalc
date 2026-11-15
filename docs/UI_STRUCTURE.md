# UI structure: which surface holds what (design)

Status: **rules agreed 2026-11-14; migration partly done** (section 6 marks each step).
Applies to OpenCalc only.
OpenDraft's command-input workflow differs too much to share this model, so it is not
a constraint (decided 2026-11-14). The shared look in `HOUSE_STYLE.md` still applies.
Related: `SPEC.md` 4.1 (window structure), `UI_REVIEW_FINDINGS.md` section 3 (the
earlier ribbon-tab idea, superseded by the Properties panel), `DYNAMIC_SHEETS.md`.

## 1. The problem

Features picked their surface one at a time. Before this work the app had the ribbon, a right-hand
Properties panel, a left dock (Functions) and twelve floating windows: About, Check
Worksheet, Colours, Find, Label, Labels, Insert Matrix, Options, Page setup, Plot view,
Keyboard shortcuts and Units. Settings of one thing are in three places depending on the
thing, and nothing says where a new feature should go.

## 2. The rule

Every feature goes on the surface its content calls for. Ask the question in the right
hand column; the first "yes" decides.

| Surface | Holds | Ask |
|---|---|---|
| **Ribbon** | Actions: commands that do something now, toggles, insert commands | Is it a verb? |
| **Properties panel** (right) | Tabs: the settings of the selected block, the worksheet's own settings, and the worksheet's problems | Is it a setting of a thing, or a list of what is wrong? |
| **Left dock** (tabs) | Lists about the document that you browse and jump around: Pages (thumbnails), Find, Functions; later labels, problems, variables and the section outline | Is it a list to look things up in? |
| **Find** (a dock tab) | Search and replace; the tab stays open while you work | Does it act on the page you are looking at, and need to stay up? |
| **Popover** (anchored under its button) | One quick choice: a colour, a matrix size | Is it one choice, then done? |
| **Dialog** (a window) | A decision the app needs before going on (unsaved changes, export anyway), and preferences that are about the app, not the worksheet (Options, Keyboard shortcuts, About) | Does the app need an answer, or is it not about this worksheet? |
| **Status bar** | State (calculated, page n of m, problems) and view toggles | Is it a fact or a view switch? |

**The Properties panel has up to three tabs, and the person chooses between them.** Selecting
something never opens the panel or switches the tab (it would keep changing under the
pointer); the one exception is that a tab with nothing to show is replaced by the worksheet's.

| Tab | Shows |
|---|---|
| The block's (named Math, Shape, Plot, Table, Picture or Text; there only while such a block is selected) | That block's settings. For math: how its result is shown (notation, decimals, unit), each an override of the worksheet's that can be left at "Worksheet" |
| Worksheet | Paper and margins, background, unit system, the default notation and decimals, headers and footers |
| Problems | What is wrong in the worksheet, each with the block it is about; Run checks opens it |

## 3. Behaviour rules

1. **No window for a setting of a selected thing.** If it belongs to a selection, it is
   in the Properties panel.
2. **No window for a worksheet setting.** It is the Properties panel with nothing selected.
   The ribbon's Page setup button stays as a verb: it opens the panel on the worksheet
   settings and clears the selection.
3. **The panel is the user's to open and close.** It is open when the app starts, opens
   when a selection has settings, and stays closed once the user closes it until they ask
   for it again (View > Properties, or the Page setup button). View > Reset layout
   restores both side panels.
4. **Dialogs are modal or one-off.** A window that stays open beside the page is a
   panel, a bar or a dock list, not a window.
5. **Windows that remain are movable and resizable**, have a title, close with Escape
   and with the title-bar button, and open at a remembered position.
6. **Every setting has exactly one home.** The Properties panel and a ribbon button may
   both reach it, but the ribbon button opens or focuses the panel rather than holding a
   second copy of the control.
7. **The ribbon never holds a form.** Small controls that act on the selection (font
   size, bold, result format) are fine. Anything with several fields is a panel.
8. **Esc closes the topmost transient thing first**: popover, then dialog, then the find
   bar, then clears the selection (`HOUSE_STYLE.md`).

## 4. Where the twelve windows go

| Window | Becomes | Notes |
|---|---|---|
| Page setup | Properties panel, worksheet view | Paper, orientation, margins, background, tint, headers and footers |
| Units | Properties panel, worksheet view (unit system); custom unit definition as a dialog | Choosing the system is a setting; defining a unit is a form |
| Label | Properties panel, region view | The tag of the selected region |
| Labels | Left dock tab | Jump to a tagged region |
| Check Worksheet | Left dock "Problems" tab | The status bar's problem count opens it |
| Find | Left dock tab (built) | Find and Replace, next and previous, match count. Chosen over a bar at the top so the page keeps its height |
| Colours | Popover | Anchored under the swatch that opened it |
| Insert Matrix | Popover | A size picker under the Insert button |
| Plot view | Stays a window for now | A zoomable inspector; revisit with the Properties panel |
| Options | Stays a dialog | About the app |
| Keyboard shortcuts | Stays a dialog | About the app |
| About | Stays a dialog | |

After this the only windows are Options, Keyboard shortcuts, About, Plot view, the
unit-definition form and the modal save/export confirmations.

## 5. How the dynamic-sheets work uses it

- Pages are added, moved and removed from the ribbon's Page group and the buttons at the
  top of the Pages tab; they act on the page in view.
- Draft view (the page with working feedback) and Render view (the page as it exports,
  read-only) are one toggle: the Render button in the Page group and the status bar.
- Draft view's feedback appears only for a reason, and the page carries no words (a
  tooltip was tried and dropped: it got in the way and could not tell overlapping blocks
  apart). Orange outline: the block is outside the margins or across a page edge, its name
  is defined more than once, or it evaluates a name nothing defines. The words are
  elsewhere. Select the block and its Properties panel has a Problems section above its
  settings (which definition is used and where the others are, how far into which
  margin). The right panel's Problems tab (Run checks) lists every block's problems,
  including the page-position ones, and outlines the block a row is pointed at. The View
  tab's Show group has Warnings and References switches for the outlines (session
  settings, not saved).
- With something selected, the blocks it reads from have a solid teal outline and the
  blocks that read from it a dashed violet one. One that is off the screen is a chip at
  the top or bottom edge that scrolls to it. Direct references only, from the
  evaluator's own rule (the last definition of a name is the one read).
- The variable registry is a **left dock list**; document properties are the Properties
  panel with nothing selected.
- Template view and Document view are a view switch in the status bar and the ribbon's
  View tab, not a dialog.
- A recalled value's source is a popover or hover card, not a window.

## 6. Order of work

Each step is its own branch, and each leaves the app consistent.

| # | Step | Size |
|---|---|---|
| 1 | **Done.** The Properties panel shows the worksheet when nothing is selected; Page setup and headers are in it; the Page setup button focuses it | M |
| 2 | Move the unit system choice there; keep the unit-definition form as a dialog | S |
| 3 | **Done.** Find is a left dock tab (not a bar) | M |
| 4 | **Partly done.** The dock has tabs: Pages, Find, Functions. Still to add: Labels, Problems, a headings outline | M |
| 5 | Label settings into the Properties panel | S |
| 6 | Colours and Insert Matrix as popovers | M |
| 7 | A test that fails when a new `egui::Window::new` is added outside an allow-list (a ratchet like `line_limit_exceptions.txt`), so the rule is enforced | S |

Step 1 came first; the other steps reuse its "nothing selected" state.

## 7. Open points

| # | Question | Recommended |
|---|---|---|
| 1 | ~~Does the panel open by itself at start~~ | **Decided:** both side panels are open at start |
| 2 | Plot view: window, or a mode of the Plot properties | Leave it; decide with step 1 |
| 3 | ~~Left dock tabs or stacked sections~~ | **Decided:** tabs |
| 4 | Can the panel be torn off to float | No |
| 5 | Remember panel open state and widths between runs | Yes (not built: nothing is persisted yet) |

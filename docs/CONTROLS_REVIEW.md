# Look and feel of the input controls, 15 November 2026

Status: **implemented on branch `ui/family-controls`** (uncommitted), following the decisions of 15 Nov 2026: the accent is red (coral `#FF8A80` for text, rings and selection on dark; `#C42E30` for fills with white text), the look follows OpenDraft, and OpenDraft's widgets are copied across. Sections 2 to 5 describe the problems and the plan as written; section 7 says what was done. Companion to `UX_REVIEW.md`.

Method: the real app rendered at 2x through the headless harness and cropped: Element panel for plot, shape, table, text and picture; Worksheet tab; Find; an open drop-down; the colour popup; Paste flyout; Options; Units; the unsaved-changes dialog; ribbon hover. Causes were then traced in `theme.rs` and the panels. I did not test real pointer or keyboard feel, tooltips, or the Slate palette.

## 1. Diagnosis in one paragraph

The app has two kinds of control. The **ribbon, tabs and the unsaved-changes dialog are hand-built** against the house style and look deliberate. Everything else (every field, drop-down, checkbox, number box and button in the side panels, Options, Units and Find) is a **stock egui widget with only its colours changed**, and the theme turns off the very things that make stock widgets read as controls: borders, a distinct fill, a visible checked state, a dimmed placeholder. So the panels feel clumsy: dark strips instead of text boxes, grey squares instead of checkboxes, labels the same colour as the values, and a different spacing rule in every file.

The sibling app has already solved this. `../OpenDraft/crates/opendraft-ui` has `text_field`, `number_field`, `dropdown`, `property_row`, `section`, `tab_strip`, `primary_button`, `secondary_button` and `icon_toggle` (about 300 lines in `widgets.rs`), and its theme draws a thin border on every interactive state. OpenCalc has none of these; `panels/controls.rs` is a 19-line `combo`.

## 2. Root causes (all verified in code)

| # | Cause | Where | Visible effect |
|---|---|---|---|
| R1 | `visuals.override_text_color = Some(theme.text)` makes every piece of text one colour, including egui's own placeholder and weak text. OpenDraft sets it to `None`. | `theme.rs:~198` | Placeholders look like entered values: "Find", "name, e.g. hand", and "left / centre / right" in the header boxes all read as typed text. |
| R2 | `widgets.inactive.bg_stroke = NONE` and `inactive.bg_fill = raised`. egui draws a checkbox box, a combo, a DragValue and a text well from these. | `theme.rs:233` | Checkbox on `surface` is #3E3E3E on #323232 (about 1.2:1) with no edge: Match case, Whole word, Include background. Text wells are `base` with no border. A DragValue is a borderless tile with a number in it. |
| R3 | Text-field focus and hover come from `selection.stroke` (1 px `border_strong`, set so selected rows get an outline) and `hovered.bg_stroke` (`border`, #474747 on #252525, about 1.4:1). | `theme.rs:~205` | Focus on a panel field is a thin grey outline; the custom controls get the 2 px blue ring the house style asks for. Two focus languages. Hover on a field is barely visible. |
| R4 | No shared field, row or form component. 5 `ComboBox` sites (widths 100, 140, 150, and auto), 15 `TextEdit`, 6 `DragValue`, 10 checkboxes, 49 button sites, each sized in its own file. | `panels/*.rs` | Ragged right edges, label columns that start at different x, field heights that vary. |
| R5 | Stock combo chevron is egui's heavy solid triangle; the rest of the app uses thin Lucide chevrons. | egui default | Combos look like a different product from the colour button and the ribbon arrows. |
| R6 | One-offs sized by hand: the colour button is 46 x 22 on `base`; ribbon small buttons 22; panel controls 28; DragValues take their text width. | `colour_picker.rs:194`, `theme.rs` metrics | Neighbouring rows have different heights and fills. |

## 3. Control by control

### 3.1 Text fields (H)
- Seen: dark `base` strips with no border and text at the left edge (Plot title, series, labels, header/footer, table cells). An empty field, such as "Legend name", looks like a divider bar. The Find box has a border only because it had focus.
- Table cells are 64 px and show "hea|" for "heading"; empty ones are dark pills with no boundary.
- Fix: one `field()` wrapper with a 26 px height, 8 px side padding, `base` fill, 1 px `border` at rest, `border_strong` on hover, 1.5 px `selection` ring on focus, `error` border only when the value is invalid. Set the placeholder colour explicitly (R1). Fill the row width by default. Select all on focus-by-Tab. Esc reverts an uncommitted edit.
- To do it robustly, draw the frame yourself around a frameless `TextEdit` rather than relying on egui's three-state border (R3).

### 3.2 Placeholder and secondary text (H)
- With R1 fixed, set `visuals.weak_text_color` to about #8C8C8C: 4.6:1 on `base`, 3.8:1 on `surface`. `text_disabled` (#646464) is only 2.6:1 on `base`, too dim for a hint.
- Captions above fields are `text_weak` 12 px, which is right, but they sit as close to the field above as to their own field (about 6 px against 4 px). Use 12 px between rows and 4 px between a caption and its field so the grouping is clear.

### 3.3 Drop-downs (M)
- Seen: raised tile, label, solid triangle. They work, but widths vary (150, 140, 100, auto) so a column of them is ragged, and the Colour choice in a plot series is a drop-down saying "Automatic" while a shape's colour is a swatch button: two controls for one thing.
- Fix: one `dropdown()` as in OpenDraft: well style (border at rest), thin chevron from the icon map, fills the row by default, popup at least as wide as the button, a check mark on the current item, 26 px rows. Use the swatch button for every colour choice.
- Keep the popup list itself (rounded, shadowed, current row highlighted); it is fine.

### 3.4 Number boxes (H)
- Seen: "Corners 0", "Width 1.5", "Margins 20.0 mm". A raised tile whose width follows the text (26 px for "0"). Nothing says it can be dragged or typed into; no unit on Corners or Width.
- Fix: `number_field()`: minimum width 72 px, right-aligned value, unit suffix (`mm`, `px`), a horizontal-resize cursor on hover, click to type, drag to scrub, Enter commits, Esc reverts, Up/Down step, Shift = 10x. Same well style as a text field so numbers and text read as one family.

### 3.5 Checkboxes (H)
- Seen at 2x: a dark rounded square, a thin tick when on, no filled state. Off and on differ by one thin glyph.
- Fix: 16 px box, 3 px radius. Off: `base` fill, 1 px `border_strong`. Hover: `raised_high`. On: `selection` fill with a dark tick (about 9:1). Disabled: `border`. Focus ring as any custom control. 24 px hit area and the label clickable. Put the label to the right, wrapped text aligned under the first line, not under the box (the "Include the background when exporting" label wraps back under the box).

### 3.6 Buttons (M)
- Three issues. (a) Panel buttons are borderless raised tiles; in the Arrange block, the table block and Options they stack as ragged wrapped rows of unequal width ("Bring to front / Bring forward / Send backward / Send to back / Lock / Delete"). (b) There is no primary state: in the unsaved-changes dialog "Save" is only a slightly lighter grey. (c) Destructive and routine actions look the same: "Remove last row" sits beside "Add row".
- Fix: three tiers in one `button()` helper. Default: `raised`, 1 px `border` (OpenDraft does the same), 26 px, 8 px padding. Primary: filled with a dark blue token (for example #2F6DB5, white text about 5.3:1) for the one default action per dialog or panel; this ties to the existing blue `selection` and to OpenDraft's accent-blue primary. Quiet: text only, for Cancel/Close. For groups of related commands use an icon row with tooltips, or a two-column grid of equal widths, never a flowing wrap. Remove the arrange and delete buttons from the Element panel altogether (the ribbon and context menu have them; see `UX_REVIEW.md` 4.3).
- Disabled: today the panel buttons fade with egui's default and the ribbon dims with `text_disabled`; "Previous/Next" and "Clear recent list" nearly vanish into their background (about 1.8:1, with no border). Use one rule: text `text_disabled`, keep the border, so the control is still seen as a control.

### 3.7 Colour well (M)
- Seen: a 46 x 22 dark box (`base`), a 26 x 16 swatch, a small chevron. Hover turns it `raised_high`. It is smaller and darker than the drop-downs beside it, and it is the only control in the panel that opens an Office-style popup.
- The popup itself is good: theme colours, standard colours, Automatic, No fill, More colours, a clear double ring on the current colour. Keep it.
- Fix: same height and fill as a drop-down (26 px, `raised`, 1 px border), 20 x 14 swatch with its own 1 px border (white and near-background colours need one), thin chevron, optional name ("Automatic"). Use it everywhere a colour is chosen, including the plot series Colour.

### 3.8 Tabs and toggles (M)
- Three tab implementations (left panel, right panel, document tabs), plus the ribbon strip. The panel tabs are text on a filled pill, which reads as buttons; there is no focus ring on them and the close button is a bare glyph with a 16 px target.
- Two-to-four exclusive choices (Neutral / Slate, Portrait / Landscape, Draft / Render, Plain / Grid) are separate buttons or a drop-down.
- Fix: one `tab_strip()` with an underline on the active tab, as in OpenDraft (that is the cheapest way to separate "tab" from "button"), 28 px high, focus ring, arrow-key movement, a 24 px close target. One `segmented()` control for exclusive choices of up to four: a single rounded container, the selected segment filled `raised_high` with `text`, the rest transparent. Use it for theme, orientation, Draft/Print, and the shape line style.

### 3.9 Ribbon controls (M)
- Hover on a ribbon tile is `raised_high` with a #474747 outline on a #3E3E3E band: about +14 in luminance and a border you cannot see (visible in the "Text region" capture). The toggled-on state ("Automatic calculation") is the pressed fill, so a hovered button and an active toggle look alike.
- "Paste" has a drop-down arrow whose menu has a single item, "Paste". A one-item menu is noise.
- Fix: hover border `border_strong`; an on-state that differs from hover: `pressed` fill plus a 2 px `selection` bar under the control. Show the split arrow only when there are two or more entries (Paste special, Paste as text, Paste values).

### 3.10 Sections and forms (H)
- Seen: the Shape tab and Worksheet tab label to the left, Plot, Table and Picture label above. Collapsible headers use a solid triangle and an indent rule. A one-series style takes about 400 px because every field has its caption above.
- Fix: `property_row()` as in OpenDraft: label column of 96 px (fixed), control fills the remaining width, label above only for multi-line fields. `section()` with an 11 px all-caps weak heading, 16 px above, 4 px below, and a thin chevron. This alone halves the height of the plot panel and ends the ragged edges.

### 3.11 What is already right (keep)
Unsaved-changes dialog (modal with dimming, clear hierarchy, destructive option in the middle, Cancel last); Options (left rail, label column, descriptions under each control, "changes apply at once"); the colour popup; combo popup lists; File menu; ribbon large buttons and group captions; the slim scrollbar; the focus ring on custom controls.

## 4. Target control spec

| Property | Value |
|---|---|
| Control height | 28 px in panels and dialogs (the theme's `CONTROL_HEIGHT`; the house style says 26, pick one and fix the doc), 24 px in the bars; nothing at 22 outside the ribbon |
| Field, drop-down, number, colour well | fill `base` (field) or `raised` (drop-down, colour); 1 px `border` at rest, `border_strong` hover, 1.5 px `selection` focus; 4 px radius; 8 px side padding |
| Checkbox | 16 px box, off `base` + `border_strong`, on `selection` fill with a dark tick, 24 px hit area |
| Buttons | default: `raised` + 1 px `border`; primary: blue token + white text; quiet: text only; min width 72 px |
| Segmented | one container, 1 px `border`, selected segment `raised_high` |
| Row | label 96 px (fixed), 8 px gap, control fills; 4 px between rows, 12 px between groups, 16 px above a section heading |
| Placeholder | `weak_text_color` about #8C8C8C |
| Focus | 2 px `selection` ring on every control, stock or custom |
| Disabled | `text_disabled`, border kept |

Check the new tokens in the existing contrast tests (`theme.rs`), including the Slate palette.

## 5. How to fix it, in order

1. **Theme pass (small, big effect).** In `theme::apply`: set `override_text_color = None` and give `fg_stroke` colours explicitly where needed; set `weak_text_color`; give `inactive`, `hovered`, `active` and `open` a 1 px border (`border`, `border_strong`, `border_strong`, `border_strong`); make checkboxes read as in 3.5 (egui draws them from these states, so the border alone fixes most of it). Re-render the Find tab, the Worksheet tab and Options and look. This is a few lines and changes every stock control at once. Risk: the ribbon's hand-painted controls do not read from these states, so they are unaffected; the house style says "flat at rest", so this is a deliberate change to HOUSE_STYLE section 4, and the sibling apps already do it.
2. **Add an `opencalc-ui` crate** (the name the naming rule gives widget-only crates) with `field`, `number_field`, `dropdown`, `checkbox`, `button` (three tiers), `colour_well`, `segmented`, `tab_strip`, `property_row`, `section`. Lift from `opendraft-ui/src/widgets.rs` and adapt to the OpenCalc `Theme`; record in `TECH_DEBT.md` that the code is duplicated until a shared crate exists, per the family-consistency rule. Keep egui widgets underneath: only styling and sizing change, so editing behaviour (IME, undo, selection) is unchanged.
3. **Migrate the panels** one at a time, replacing `panels/controls.rs`: Element tabs first (shape, plot, math, text, picture), then Worksheet, Find, Options, Units, Label, Matrix. Delete the per-file widths. Each migration is a visible before/after.
4. **Tabs and ribbon states** (3.8, 3.9).
5. **Table cell editing on the page** (separate item, see `UX_REVIEW.md` 5.2); a fixed-width cell in a panel cannot be fixed by styling.

Verify each step by rendering at 2x, as above, and by looking; the existing `shots` tests do the 1x version. A smoke test per helper (height, hit area, focus ring painted) will keep the spec from drifting.

## 6. Decisions for James

- Primary button colour: blue (matches OpenDraft and the existing selection blue) or neutral-light? I recommend blue, with red kept for the logo and the Home tile.
- Is it acceptable to change HOUSE_STYLE section 4 from "flat at rest, no outline" to "thin border on inputs and buttons"? Without it, fields and checkboxes cannot be made to read well on `surface`.
- Panel tabs: underline (recommended) or filled pill?
- Should `opencalc-ui` be copied from `opendraft-ui` now, or should the shared widgets move to `../OpenAppTemplate` first so all three apps take them from one place?

## 7. What was done (branch `ui/family-controls`)

- **Theme (`theme.rs`):** forced text colour removed (placeholders are dim again); every interactive state has a 1 px border as in OpenDraft; selection and primary fills are the accent; `selection` (focus ring, caret, canvas frame, crosshair) is coral on dark chrome and `#C62828` on paper; control height 26 as in the house style.
- **`widgets.rs`, `widgets/dialog.rs`, `widgets/nav.rs`:** `primary_button`, `secondary_button` (pills), `edit`, `edit_sized`, `number_field`, `dropdown`, `choice`, `checkbox` (accent box with a tick), `property_row`, `form`, `section_header`, `tab_strip` (underline), `segmented`, `dialog` (one header, centred, Esc closes).
- **Migrated:** Element tabs (math, shape, plot and its series and axes, table, picture, text), Worksheet tab and header editor, Find, Functions (no longer greyed out), Options (as a dialog, theme as a segmented control), Units, Insert Matrix, Label, Labels, About, Shortcuts, Colours, the save prompt's buttons, the Home page's "Clear unpinned", the colour well, and both side-panel tab strips.
- **Smaller fixes on the way:** menu shortcuts read `Ctrl+Shift+]` and not `Ctrl+Shift+CloseBracket`; the Units error is `error` coloured, not accent; "An .ocalc worksheet" on Home.
- **Not done:** the Plot view window keeps egui's frame (it resizes); the ribbon's own controls, document tabs and status bar are unchanged; table cells are still edited in the panel and not on the page; no text-colour swatch has a selected state.

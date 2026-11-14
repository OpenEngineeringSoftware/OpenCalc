# Dynamic sheets: sections, templates, document variables (design)

Status: **proposal, partly built.** Written 2026-11-14; section 10 says what exists:
phase 1 and the Fixed-section half of phase 3. The registry, repeating sections and
collections are not built. Roadmap context:
`ROADMAP.md`, "Dynamic sheets". Related: `DOCUMENT_FEATURES.md` (templates, headers),
`DATA_IO.md` (Table region), `ARCHITECTURE.md` (evaluator), `FILE_FORMAT.md`.

Labels: **[decision]** a choice made in discussion, **[proposal]** recommended but not
agreed, **[open]** needs an answer before building.

## 1. The problem

1. **Pages and flow are mixed up.** Regions are placed freely, but pages are implied by
   how far down the content reaches (`canvas/page.rs`, `page_count`). A page appears or
   vanishes as content moves, a region can straddle a page edge or sit in the gap (export
   then clips it), and there is no way to say "this starts a new page".
2. **Similar sheets mean copy and paste.** A calculation note for twelve beams is twelve
   copies of one layout. Editing the method means editing all of them.
3. **A value shown twice is typed twice.** There is no way to say "the result from page 2"
   in a summary; headers know only `{page}`, `{pages}` and `{title}` (`document/header.rs`).

Mathcad has page breaks but, as far as I know, no templated repeating sheets. This would
be a real difference. (Not checked against current PTC documentation.)

## 2. Principles

1. **The working document always shows the document as presented.** Template logic is
   edited in its own view and never leaks into the final layout. [decision]
2. **Data, logic and flow live in a sidebar, not in the blocks.** A block presents as a
   block; the Variables panel says what is a variable, what drives what, and what repeats.
   [decision]
3. **A calculation can always be followed on the page.** A reviewer reads inputs to
   results in the printed document (`SPEC.md` 1.1). The panel adds control; it must not
   become a place to hide logic. [decision]
4. **A recalled value is never obscured** (section 4.3). [decision]
5. **Calculation stays in the blocks.** The panel names and routes values; it does not
   hold equations. One source of truth. [proposal]

## 3. The model

```
Worksheet
  properties            title, author, project, revision, ... (section 4.2)
  variables             the registry (section 4)
  sections[]            ordered; each one is Fixed or Repeating (section 5)
    Fixed:      a canvas that flows over pages (today's behaviour)
    Repeating:  a template canvas + a driver (section 6)
  templates[]           layout masters: headers, footers, title block, borders (section 5.3)
```

Evaluation order is still by dependency graph, not layout (`SPEC.md` 3.6). Sections add a
scope, not an order: see section 6.3.

## 4. Document variables

### 4.1 The registry
A variable is a named entry with a **binding**, a display name, a unit, a description and
a kind:

| Kind | Source | Used by |
|---|---|---|
| Built-in | the app: `page`, `pages`, `date`, `filename`, `section`, `instance`, `instance_index`, `instance_count` | fields in text, headers, footers |
| Property | the user, once per worksheet: title, author, project number, revision, status, checked by, ... plus user-defined ones | fields, title blocks |
| Output | **bound to a block's result**, for example `A = 2*pi*r` exposed as `calculated_area` | fields, other sections, summaries |
| Input | defined in the panel (a driver column or an input value); blocks read it | blocks, fields |
| Collection | an output published by a Repeating section, seen outside it as one value per instance | summaries (section 6.4) |

**"Make document variable"** on a block (context menu and panel) creates an Output. The
block gets a small badge so the page shows that it is exposed. Renaming in the panel
changes the display name and every field using it. A variable is a **binding, never a
copy**: it follows the block, and deleting the block marks the variable orphaned and warns.

### 4.2 Fields
Wherever text is allowed (text regions, headers and footers, table cells, plot titles and
labels) a field is `{name}` or `{name:format}`. The format reuses the result display code,
so a field matches the equation beside it. This extends the three tokens headers have
today; their handling in `document/header.rs` becomes one resolver.

Lookup order: instance, then section, then properties, then built-ins, then outputs.

- **Unresolved** shows as `{name}` with a visible warning marker. Never blank, never the
  last known value.
- **Dates** default to frozen on export so a signed-off note does not change when reopened
  (`header.rs` deliberately has no date field today). [open: default]
- **Cycles:** a field inside a block that depends on that block's own result is refused.

### 4.3 Rules for recalled values [decision]
When a value from one place is shown in another, the reader can always see where it came from.

1. A recall is always a live reference. A number cannot be typed so that it looks like one.
2. It is styled differently from typed text, and click or hover shows the source (block,
   page, variable) with one action to jump there.
3. The source must be on a presented page. A variable bound to a hidden, collapsed or
   template-only block is warned about and flagged.
4. A recall uses the source's units and precision. Another precision or unit is allowed
   but the recall is marked as reformatted. Units are never dropped silently.
5. An orphaned or unresolved reference stays visible as a warning.
6. A **review mode** prints the source beside each recalled value ("from p.2, Beam check"),
   off for normal output.

### 4.4 Names in equations [open]
Can an equation use `calculated_area` directly, or is a variable's name only a field and
display name? Direct use puts the registry in the maths namespace: powerful, but it needs
a clash rule with names blocks already define. Proposal: field and display name first;
add direct use later with the clash rule "a block-defined name wins and the variable is
flagged".

### 4.5 Explicit or listed [open]
Does a value appear in the panel only when promoted, or does the panel list every named
result for promotion? Proposal: explicit, with a "suggested" list.

## 5. Sections and templates

### 5.1 Sections
A section is a run of pages. **Fixed** sections are today's canvas: free placement, pages
flow from content. **Repeating** sections are section 6. Sections have names ("Cover",
"Beam check", "Summary"), so page structure is visible instead of inferred.

### 5.2 Two views [decision]
- **Document view** (default): the finished worksheet. Fixed sections are edited directly.
  Pages generated from a Repeating section are shown as they will print, with every
  instance's values, and are read-only here.
- **Template view:** edits a Repeating section's layout and logic, and the layout masters.
  It shows one chosen instance or placeholders.
- Clicking generated content in Document view jumps to the matching block in Template
  view, like "go to master" in InDesign.

Generated pages are never half-edited copies, so they cannot drift from the template.
Each instance shows its full working, which satisfies principle 3.

### 5.3 Layout templates
Headers, footers, title blocks, borders and backgrounds are today's page setup plus
`.ocalct` (`DOCUMENT_FEATURES.md`). Proposal: they become layout templates applied per
section, edited in Template view. [open: one concept or two. A repeating section's
template and a layout master are related but not the same; recommended to unify them in
one Template view, with a repeating section being a template plus a driver.]

### 5.4 Page breaks and boundaries
- Page boundaries are drawn with numbers; the gap is shaded as non-printing.
- A manual **page break** inside a Fixed section pushes the content below it to the next page.
- A region crossing a page edge is warned about with "move to next page". [open: warn or
  move automatically; start with the warning]
- Document view can switch between Page view and Continuous view.

## 6. Repeating sections

### 6.1 Driver
A Repeating section is driven by a **table**: one row per instance, one column per input.
The first driver is the existing Table region (`document/table.rs`, which already
evaluates to a named matrix, with CSV import). Later: a numeric range (`n = 1..10`) for
sweeps, Excel import. Each column becomes an Input variable scoped to the instance; a
column can be a label used as `{instance}`.

### 6.2 Template
The template is an ordinary canvas. It reads Inputs and outputs of earlier sections and
produces outputs. It may flow over several pages per instance. [open: one page or
several; several is more general, and harder for page numbering]

### 6.3 Scope and order
- Earlier sections' variables are visible inside an instance.
- Instance variables are local; only **published** outputs leave.
- Each instance is an independent evaluation with its inputs bound, so instances cannot
  affect each other. This is also what lets them be evaluated on demand.
- Nesting is not supported in the first version.

### 6.4 Collections (fan-in)
Inside a Repeating section `result` is one value. After it, `result` is a **collection**,
one value per instance.

- Accessors: `result.max`, `.min`, `.sum`, `.mean`, `.count`, `.first`, `.last`,
  `result[3]`. In maths, `max(result)` works on the same type.
- **Which instance:** `result.max_at` gives the instance label, so a summary can say
  "governing case: B7, 0.94".
- **Failed instances** are skipped with a visible warning ("11 of 12 instances"); a
  silently wrong `.max` is worse than an error.
- Units carry through: a collection in kN has `.max` in kN.
- Collections are a real value type in the evaluator, so equations on a summary page can
  use them too. [open: same name inside and outside (convenient, but one name has two
  meanings, so show a collection chip) or an explicit `result.all`]

### 6.5 Overrides [open]
Beam 7 needs one extra note. Without a limited override the user returns to copy and
paste. Proposal: an instance may add regions and replace a text block, clearly marked as
an override, and "reset to template" removes it. Nothing else is overridable.

## 7. Cost and risk

- **Evaluator:** instance evaluation with bound inputs and a collection value type. The
  largest change. Evaluate only the previewed instance on screen, all of them on export
  and when a publish needs them, so `PERFORMANCE.md` budgets hold.
- **Worker and revisions:** results are keyed by (instance, region); the revision protocol
  (`ARCHITECTURE.md` D8) must carry the instance.
- **File format:** sections, registry, drivers and overrides. No migration: per the
  repository's current decision there are no users, so formats change in place. (This
  conflicts with the ROADMAP rule "a format change needs a `FORMAT_VERSION` bump and a
  migration"; resolve by amending that rule.) [open]
- **Region IDs** restart per sheet today; instances need a scoped id.
- **Discoverability:** two views raise "where do I edit this?" The jump action and a
  label on generated pages are the answer.
- **Siblings:** check how OpenDraft and OpenPath handle pages first; keep the three
  consistent (`CLAUDE.md`). [open]

## 8. Phases

Each phase lands on its own branch and is useful alone.

| # | Phase | Size | Notes |
|---|---|---|---|
| 1 | **Done.** Make the current model visible: page numbers, shaded gap, "Page n of m"; straddle warning. The manual page break became the section break (phase 3) | S to M | Independent of the rest |
| 2 | Variable registry, Properties, field resolver, Variables panel, recall rules | L | Replaces the header token code |
| 3 | **Partly done.** Sections (Fixed only) exist as section breaks, with a Draft view. Not done: Template and Document views, layout templates | L | The model change; no repeating yet |
| 4 | Scoped evaluation, driver table, Repeating sections, instance stepper | L | The evaluator change |
| 5 | Collections and fan-in, `max_at`, failed-instance handling | M | |
| 6 | Export and headers per instance; range driver, Excel import | M | |
| 7 | Overrides and review mode | M | |

## 9. Open decisions

| # | Question | Recommended |
|---|---|---|
| 1 | Explicit promotion, or panel lists named results (4.5) | Explicit, with suggestions |
| 2 | Variables usable by name in equations (4.4) | Later, with a clash rule |
| 3 | Layout masters and repeating templates: one concept or two (5.3) | One |
| 4 | Per-instance overrides (6.5) | Limited, marked |
| 5 | Instance is one page or several (6.2) | Several |
| 6 | Same name inside and outside a repeating section (6.4) | Same name, with a chip |
| 7 | Straddling regions: warn or move (5.4) | Warn first |
| 8 | Date field default on export (4.2) | Frozen |
| 9 | Format migration rule (7) | Amend the roadmap rule |
| 10 | Sibling apps' page models (7) | Check before phase 3 |

## 10. What is built (2026-11-14)

The design above used "section" for a run of pages with its own name, headers and
footers. What exists is a **section break**, which fits that and the Fixed section:

- **Model.** `Section { name, start_page, headers, at }` (`FILE_FORMAT.md` 6b). A break
  starts a new page at `start_page`; `at` is where the break sits on the page above
  (distance down from its top margin). `Edit::SetSections`, `Edit::ShiftRegions` and
  `Edit::SetBreak` (one undo step per drag).
- **Insertion.** Page > Section Break puts the break at the insertion point (or under the
  selection). What lies below moves onto the new page, locked blocks included. The line
  never strikes through a block.
- **On screen.** A blue line with its name under it: on the page where it was put in Page
  view (nothing in the gap), across the break in Draft view. Drag it freely; blocks change
  sides live; click selects it (settings in the Properties panel); Delete removes it.
- **Draft view.** Pages run on with unused space cut; a page ends at its break line.
  Margin guides are shown at the sides only, since headers and footers are not drawn.
- **Fields.** `{section}` joins `{page}`, `{pages}` and `{title}`.

Differences from the proposal: the page is still free placement (no flowing text), a
break is a position rather than a container, and there is no list of named sections yet.

Known gaps: removing a break does not pull content back up; a drag moves blocks only
between the two pages beside the break; pulled blocks can overflow the page (the straddle
warning shows it); Draft view hides header and footer text; a break without `at` falls
back to the foot of its page.

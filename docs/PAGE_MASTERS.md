# Page masters (design and status)

Written 2026-11-16. Decided with James the same day; the decisions are marked **[decision]**.

## 1. What and why

A **page master** is a named page of blocks that shows behind the pages that use it, as in
InDesign or Affinity. A worksheet has several masters; each page uses one or none. What
repeats from page to page (a banner, a title block, a footer with the page number) is drawn
once, and changing the master changes every page that uses it.

This is the answer to "can I make the title block once": a copy (the `.ocalct` start-from
file) goes stale, a linked master does not. A `.ocalct` file will carry its masters, so the
two work together. The word "template" stays with `.ocalct`; this feature is the **page master**.

## 2. Decisions

1. **Masters own headers and footers.** [decision] A footer is a text block on the master
   holding `{page}` or `{pages}`. The Page setup header and footer text and "different first
   page" go away: page 1 simply uses another master. One mechanism, not two.
2. **A master presents; it does not calculate.** [decision] Its blocks are text, shapes and
   pictures only. Its text may hold fields: `{page}`, `{pages}`, `{title}` and, as in any text,
   `{name}` for a variable of the worksheet.
3. **Title-block data comes from ordinary variables.** [decision] Project number, revision and
   checked-by are defined as values in the worksheet and read with `{name}`. No Properties
   panel in this version.
4. **No page-level override.** [decision] A master item cannot be changed on one page. Add it
   only if people ask.
5. **Pages past the last recorded choice repeat it.** [decision] A master chosen for the only
   recorded page is on every page, including pages that appear because the content reaches further
   down. Choosing a master for one page changes only that page; "Use for all pages" sets them all.
6. **A new page uses the master of the page before it,** so adding calculation pages keeps
   the look. Moving or removing a page moves the choices with it.
7. On a page, master content is behind the page's own, cannot be selected there, prints
   underneath, and shows in Draft and Render view alike.

## 3. Model (built, stage 1)

- `Worksheet.masters: Vec<Master>` (`Master { id, name, regions }`) and
  `page_masters: Vec<Option<MasterId>>` by page number, trailing "none" dropped.
- A block on a master is found by its number like any other (`Worksheet::region`,
  `region_mut`), so every existing edit (text, fill, move, size, runs) works on it. Block numbers
  share one counter with the pages', so a number is never used twice.
- `Edit::SetMasters` replaces all masters (adding, renaming, removing and adding or removing a
  block are all this edit, so each undoes exactly, with the pages' choices restored) and
  `Edit::SetPageMasters` sets the choices. Builders: `add_master_edit`, `rename_master_edit`,
  `remove_master_edit`, `add_to_master_edit`, `remove_from_master_edit`, `assign_master_edit`.
- `insert_page_edit`, `remove_page_edit` and `move_page_edit` carry the choices (one undo step).
- File: `masters` and `page_masters` in `worksheet.json` (`FILE_FORMAT.md` 6c). A calculation on
  a master, a repeated master or block number, or too many masters refuses the file; a page that
  names a master the file lacks uses none (reported).
- `math_regions()` and `plot_inputs()` read the pages only, so a master is never evaluated.

## 4. Stages

| # | Stage | Status |
|---|---|---|
| 1 | Core model, edits, page operations, file format, tests | **Done** (2026-11-16) |
| 2 | Draw masters: behind each page in Draft and Render view and in PNG and PDF export; `{page}`, `{pages}`, `{title}` in text; the page's number reaches the painter | **Done** (2026-11-16). The old header and footer still draw too, until stage 4. A master cannot be edited from the app yet (stage 3). |
| 3 | Pages panel: a Master drop-down per page; a Masters list with add, rename, delete; Edit master switches the canvas to the master with a clear banner | **Done** (2026-11-16). Paste is switched off while a master is open. |
| 4 | Retire headers and footers: remove `HeaderFooter`, `SetHeaders`, the header editor and the Page setup controls; a worksheet starts with a "Standard" master holding a page-number footer | **Done** (2026-11-16). New blank worksheets start with Standard ("Page n of m", small and grey, centred in the bottom margin) on every page. Opened files are not given one. |
| 5 | `.ocalct` carries its masters; File > New from template | **Done** (2026-11-16). A template is a worksheet file, so it already carried masters, their choices and the document data (now tested). File > New > **New calculation note** is a built-in starting point: a banner and footer master, the title-block data, a Project Details form and Calculations and Conclusion headings. |

## 4a. Editing a master (built, stage 3)

- **Edit** on a master in the Pages tab (or New master) switches the whole canvas to that
  master: one page, none of the document's own blocks, no other masters, no old header or footer.
  A coloured strip says "Editing master ..." with a Done button, the Pages tab and the status bar
  say so too. Done goes back to where the document was scrolled to. [decision: a view switch,
  not a separate tab]
- Block commands act on the master: Insert Text, Picture and shapes, Delete, Duplicate, Select all,
  align and draw order, moving and typing. Typing on the blank page makes text. They are the
  ordinary edits (`Edit::SetMasters` for adding and removing), so undo and redo work in either view.
- Switched off, with the reason on hover: Math, Area, Plot, Table, Matrix, Range, Solve block and
  Program, the page commands, Recalculate, Check, Find and Replace.
- Copy, cut and paste work on a master (calculations in what is pasted are left out, with a message if that is everything). Pasted blocks keep their styling, fill and border.
- Master content on a page cannot be selected there. Resting on it shows "Page master: double-click to edit it", and a double click opens that master with the block selected.
- Find and Replace search the page masters when **Search page masters** is ticked (off by default). A match on a master opens that master; one on a page goes back to the document. Replace all is one undo step either way.

## 4b. Document data and the calculation note (built)

- **Document data** is the answer to decision 3: a list of named text values kept in the worksheet
  (`properties`), edited in the Document data window (Worksheet > Document data), read anywhere with `{name}`. It
  beats a variable of the same name; an empty one is blank in a print and flagged in Draft. Insert value
  lists it first. (Decision 3 said "ordinary variables"; a form is easier and keeps the
  title block off the page, so the form replaced that for title-block data. Variables still work
  for anything that is calculated.)
- **New calculation note** (File > New and the Home page) makes a worksheet with the data, the
  master and a first page laid out from the page setup.
- **Data box** (Insert > Data box) is the block that writes to the document data, kept apart from text so it is
  plain which is which: a label, and a bordered, tinted (in Draft) box that edits one named piece of
  data in place, with its own Data box tab on the ribbon. A text block with a field in it only shows the data. The
  calculation note's Project Details are data boxes.
- **Wrap** and **If too long** (cut off, ellipsis or shrink to fit) are text options for text blocks and data boxes.
- **Text alignment** (left, centre, right, on the Text tab) was added so the footer can be
  centred across the page; it is part of a text block's style.

## 5. Open points

- Does a master's page have its own margin box (so a footer can sit in the margin)? Proposal:
  positions are from the page's top left, so a block may sit anywhere, margin included.
- Which master a new worksheet starts with, and whether "none" stays an option. Proposal: a
  starting "Standard" master with a centred page number (stage 4), and "None" stays.
- Selecting master content from a page (a shortcut to edit it) is a convenience for later.

//! The worksheet canvas (spec section 4.2): one custom widget that owns pan,
//! zoom, painting, hit-testing, selection and drag.
//!
//! The pass reads the document and emits [`CanvasCmd`]s; the app applies them
//! after the frame, so the document is never mutated while it is being
//! iterated (rule R3). Selection, editing, drag and measured sizes are UI state
//! and live in [`CanvasUi`], not in the document.

mod abandon;
pub mod adapt;
pub mod align;
mod chrome;
mod editor;
mod errors;
mod feedback;
pub mod fields;
mod grid;
pub mod grip;
pub mod hit;
pub mod magnet;
pub mod masters;
mod nudge;
mod overlay;
pub(crate) mod page;
pub(crate) mod page_marks;
pub(crate) mod paint;
pub mod picture;
pub mod plot;
mod pointer;
pub(crate) mod references;
pub mod resize;
mod result;
pub(crate) mod separate;
mod shape;
mod table;
pub mod text_style;
pub(crate) mod unit_slot;
pub mod view;

use eframe::egui::{self, Pos2, Rect, Sense, Stroke, Ui};
use opencalc_core::document::{PageSetup, Point, Region, RegionId, ShapeKind, Size};
use opencalc_core::edit::Edit;
use opencalc_core::eval::Output;
use opencalc_core::registry::UnitSystem;

use crate::theme::Theme;
use adapt::{rect_of, Sizes};
use pointer::drag::Drag;
pub use view::CanvasView;

/// Read-only inputs the canvas needs besides the document.
pub struct Env<'a> {
    /// The window theme: the desk, selection and overlays.
    pub theme: &'a Theme,
    /// The palette of what is drawn on a page (see `Theme::paper`).
    pub paper: &'a Theme,
    pub page: PageSetup,
    /// Header and footer text, and the title its `{title}` field shows.
    pub headers: &'a opencalc_core::document::HeaderFooter,
    pub title: &'a str,
    /// The least number of pages the worksheet keeps.
    pub min_pages: usize,
    /// Who reads what, for the reference marks; `None` when nothing is selected.
    pub refs: Option<&'a opencalc_core::eval::References>,
    pub output: &'a Output,
    /// Manual calculation and the results are out of date: draw them dimmed.
    pub stale: bool,
    pub units: UnitSystem,
    pub show_grid: bool,
    pub snap: bool,
    /// A text box elsewhere in the window (the Functions search) holds the keyboard.
    pub text_box_focus: bool,
    /// Render View: only what the export prints. No grid, margin box, labels,
    /// warnings, selection or insertion point, and nothing can be edited.
    pub render: bool,
    /// How results are shown unless a block sets its own: the worksheet's default.
    pub defaults: &'a opencalc_core::document::ResultFormat,
    /// Draft view marks blocks that have problems.
    pub show_warnings: bool,
    /// A block the Check window is pointing at, to be outlined.
    pub highlight: Option<RegionId>,
    /// Regions that hold matches for the open Find window.
    pub found: &'a crate::app::finding::Found,
    /// The page masters, and the one each page uses (see `PAGE_MASTERS.md`).
    pub masters: &'a [opencalc_core::document::Master],
    pub page_masters: &'a [Option<opencalc_core::document::MasterId>],
    /// How many pages there are, for `{pages}` and for the page a block is on. Set by
    /// whoever paints, once the count is known.
    pub page_count: std::cell::Cell<usize>,
    /// While a master is painted onto a page: that page's number from 1. A block of a page
    /// is on the page its top is on instead.
    pub on_page: std::cell::Cell<Option<usize>>,
}

/// What the canvas asks the app to do after the frame.
#[derive(Debug, PartialEq)]
pub enum CanvasCmd {
    /// A change to the document.
    Edit(Edit),
    /// A gesture ended (mouse released, in-place editing finished): the next
    /// edit starts a new undo step.
    Seal,
    /// Put the remembered caret of a text region at this character, forgetting what was
    /// marked: after something was inserted from outside the page.
    TextCaret(RegionId, usize),
    /// Typing on the blank page: make a math region at the insertion point holding
    /// this text, and open it for editing.
    TypeAhead(String),
    /// A shape drawn with the drawing tool: make it with this box and select it.
    DrawShape {
        kind: ShapeKind,
        pos: Point,
        size: Size,
        /// A line only: starts at the right edge, starts at the bottom edge.
        flip: (bool, bool),
    },
}

/// Ephemeral per-sheet UI state. Not part of the document.
pub struct CanvasUi {
    pub selection: Vec<RegionId>,
    pub editing: Option<RegionId>,
    /// Characters to select when the editor next opens (a template just inserted).
    pub preselect: Option<(usize, usize)>,
    /// The characters selected in a text region being edited, remembered after
    /// the editor closes so a style button applies to them: region and char range.
    pub text_sel: Option<(RegionId, usize, usize)>,
    /// Where the caret was in the text region last edited (a character index), so a
    /// control outside the page can insert text there: region and place.
    pub text_caret: Option<(RegionId, usize)>,
    /// What was being edited at the end of the last frame.
    last_editing: Option<RegionId>,
    /// Ask the in-place editor to take keyboard focus on its next frame.
    pub focus_edit: bool,
    /// The editor opens with the caret at the start rather than the end (the
    /// crosshair came in from the left or above).
    pub enter_at_start: bool,
    /// The math editor's text, caret and selection while a math region is edited.
    pub field: Option<editor::Field>,
    /// The unit being typed into the slot after a result.
    pub unit_edit: Option<unit_slot::UnitEdit>,
    /// The drawing tool: the next drag draws a shape of this kind (Escape or a
    /// finished shape puts it away).
    pub pen: Option<ShapeKind>,
    /// Where the next inserted region goes (document space).
    pub insert_at: Pos2,
    /// The snap grid (from the settings; `OpenSheet::set_grid` changes it).
    pub grid: crate::settings::GridSpacing,
    /// That grid anchored to the page margins, as of the last frame.
    pub snapper: view::Snapper,
    /// The last click was on blank page, so typing starts a math region there.
    pub armed: bool,
    /// An arrow key is moving the selection (one undo step until it is let go).
    pub nudging: bool,
    /// Content sizes measured by the last paint.
    pub sizes: Sizes,
    /// Fit the page width into the viewport on the next frame (set when a
    /// worksheet is first shown).
    pub fit_pending: bool,
    /// Viewport width at the last frame, so a resize can keep the view centred.
    last_width: f32,
    /// Lines to show where the drag in progress snapped to another region's edge.
    guides: Vec<magnet::Guide>,
    drag: Option<Drag>,
}

impl Default for CanvasUi {
    fn default() -> Self {
        CanvasUi {
            selection: Vec::new(),
            editing: None,
            preselect: None,
            text_sel: None,
            text_caret: None,
            last_editing: None,
            focus_edit: false,
            enter_at_start: false,
            field: None,
            unit_edit: None,
            pen: None,
            insert_at: Pos2::new(40.0, 40.0),
            grid: Default::default(),
            snapper: view::Snapper::plain(crate::settings::GridSpacing::default().step()),
            // The initial insertion point is ready for type-to-create, just like
            // the point after moving the crosshair or clicking the blank page.
            armed: true,
            nudging: false,
            sizes: Sizes::new(),
            fit_pending: true,
            last_width: 0.0,
            guides: Vec::new(),
            drag: None,
        }
    }
}

impl CanvasUi {
    /// Forget anything that refers to regions that no longer exist (after undo,
    /// redo or delete).
    pub fn retain_existing(&mut self, regions: &[Region]) {
        let exists = |id: &RegionId| regions.iter().any(|r| r.id == *id);
        self.selection.retain(exists);
        if self.editing.is_some_and(|id| !exists(&id)) {
            self.editing = None;
        }
        self.sizes.retain(|id, _| exists(id));
    }

    /// Let go of the selection and of anything being edited or drawn, as when Render view
    /// takes over: none of it is shown there.
    pub fn leave_editing(&mut self) {
        self.selection.clear();
        self.editing = None;
        self.field = None;
        self.unit_edit = None;
        self.text_sel = None;
        self.text_caret = None;
        self.pen = None;
        self.armed = false;
        self.cancel_gesture();
    }

    /// Drop any drag in progress (after undo or redo changed the document under it).
    pub fn cancel_gesture(&mut self) {
        self.drag = None;
        self.guides.clear();
    }
}

pub struct CanvasOut {
    pub cmds: Vec<CanvasCmd>,
    /// The canvas's response, for the right-click menu.
    pub response: egui::Response,
    /// Screen rectangle the canvas occupied.
    pub viewport: Rect,
    /// The page in view (counting from 1) and the number of pages.
    pub page: (usize, usize),
}

/// Everything the pointer logic reads, bundled so functions take one argument.
struct Scene<'a> {
    env: &'a Env<'a>,
    regions: &'a [Region],
    view: &'a CanvasView,
    origin: Pos2,
}

pub fn show(
    ui: &mut Ui,
    env: &Env,
    regions: &[Region],
    view: &mut CanvasView,
    st: &mut CanvasUi,
) -> CanvasOut {
    let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    let origin = rect.min;
    let painter = ui.painter_at(rect);
    let theme = env.theme;
    let mut cmds = Vec::new();

    if st.fit_pending && rect.width() > 1.0 {
        *view = page::fit_width(&env.page, rect.size());
        st.fit_pending = false;
    } else if st.last_width > 1.0 && rect.width() > 1.0 {
        // On a resize keep the same document point at the middle of the viewport,
        // so a centred page stays centred.
        view.offset.x += (rect.width() - st.last_width) / 2.0;
    }
    st.last_width = rect.width();
    // Pages exist as far down as content reaches, and as far as the worksheet's own count.
    let pages = page::pages_needed(
        &env.page,
        page::content_bottom(regions, &st.sizes),
        env.min_pages,
    );
    env.page_count.set(pages);
    pointer::navigate(ui, &resp, origin, view);
    st.snapper = view::Snapper::new(st.grid.step(), &env.page);

    // The pages, and the grid inside their margins.
    for page in page::paint(&painter, rect, view, origin, &env.page, pages, env) {
        if env.show_grid && !env.render {
            let on_page = painter.with_clip_rect(page.area.intersect(rect));
            grid::grid(&on_page, page.area, view, page.anchor, env.paper, st.grid);
        }
    }

    for k in 0..pages {
        let page = view.rect_to_screen(page::page_rect(&env.page, k), origin);
        if page.intersects(rect) {
            masters::paint_page(ui, &painter, env, k, (page, view.zoom));
        }
    }

    for r in hit::back_to_front(regions) {
        let screen = view.rect_to_screen(rect_of(r, &st.sizes), origin);
        if !screen.intersects(rect.expand(100.0)) {
            continue;
        }
        let editing_here = st.editing == Some(r.id);
        let size = paint::region(ui, &painter, env, r, screen.min, view.zoom, editing_here);
        // While a region is edited, the editor sizes it from the form it is
        // typesetting (holes and all), which the strict parse measured here can
        // differ from; two writers made the frame lag behind the content.
        let editor_sizes_it = editing_here && st.field.is_some();
        if r.kind.is_auto_sized() && !editor_sizes_it {
            st.sizes.insert(r.id, size);
        }
    }

    let middle = view.screen_to_doc(rect.center(), origin).y;
    if env.render {
        // The page as it prints: no marks of any kind, and nothing to click.
        return CanvasOut {
            cmds,
            response: resp,
            viewport: rect,
            page: (page::page_at(&env.page, middle, pages) + 1, pages),
        };
    }
    let chips = feedback::draft_marks(
        ui,
        &painter,
        env,
        regions,
        (view, origin, rect),
        (st, pages),
    );
    chrome::selection(&painter, env.paper, regions, view, origin, st);

    overlay::marks(ui, &painter, view, origin, regions, st, theme);
    feedback::find_wash(&painter, env, regions, (view, origin), &st.sizes);

    let was_editing = st.editing.is_some();
    overlay::edit_overlay(ui, env, regions, view, origin, st, &mut cmds);
    if st.editing.is_some() {
        st.unit_edit = None;
    }
    unit_slot::edit(ui, env, regions, st, &mut cmds);
    if st.editing.is_none() {
        // (A key that just ended editing has already placed the crosshair.)
        if !was_editing {
            if st.selection.is_empty() {
                overlay::move_crosshair(ui, regions, st);
            } else {
                // Selection wins over the crosshair: arrows move what is selected,
                // and Escape lets go of it (so the arrows move the crosshair again).
                nudge::nudge(ui, env, regions, st, &mut cmds);
                nudge::edit_on_enter(ui, regions, st, &mut cmds);
                let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if escape && st.pen.is_none() && !ui.ctx().wants_keyboard_input() {
                    st.selection.clear();
                }
            }
        }
        if st.editing.is_none() {
            overlay::crosshair(&painter, view, origin, st, env);
            overlay::type_to_create(ui, st, &mut cmds);
        }
    }
    // A click on a reference chip scrolls to its block and is not a click on the page.
    let on_chip = references::click(ui, &chips, regions, &st.sizes, view, rect);
    let scene = Scene {
        env,
        regions,
        view,
        origin,
    };
    if !on_chip {
        pointer::pointer(ui, &resp, &scene, st, &mut cmds);
    }

    abandon::remove_if_empty(st, regions, &mut cmds);
    overlay::marquee(&painter, view, origin, st, env.paper);
    for g in &st.guides {
        let at = view.doc_to_screen(Pos2::new(g.at, g.at), origin);
        let (a, b) = if g.vertical {
            (Pos2::new(at.x, rect.top()), Pos2::new(at.x, rect.bottom()))
        } else {
            (Pos2::new(rect.left(), at.y), Pos2::new(rect.right(), at.y))
        };
        painter.line_segment(
            [a, b],
            Stroke::new(1.0_f32, env.paper.selection.gamma_multiply(0.8)),
        );
    }
    chrome::pen_preview(ui, &painter, env, env.paper, view, origin, st);
    CanvasOut {
        cmds,
        response: resp,
        viewport: rect,
        page: (page::page_at(&env.page, middle, pages) + 1, pages),
    }
}

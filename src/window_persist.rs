//! Persist floating debug window layouts (open / collapsed / pos / size) to JSON.
//!
//! egui remembers position/size only within a process. This module snapshots
//! layouts to disk so windows restore after restart. Safe to use from an
//! engine-hosted egui pass (no eframe required).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::collapsing_header::CollapsingState;
use egui::{AreaState, Context, Id, Pos2, Vec2};
use serde::{Deserialize, Serialize};

/// Per-window layout snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowLayout {
    pub open: bool,
    /// `true` = title bar only (collapsed).
    pub collapsed: bool,
    pub pos: [f32; 2],
    pub size: [f32; 2],
}

impl WindowLayout {
    pub fn new(open: bool, pos: Pos2, size: Vec2) -> Self {
        Self {
            open,
            collapsed: false,
            pos: [pos.x, pos.y],
            size: [size.x, size.y],
        }
    }

    pub fn pos2(&self) -> Pos2 {
        Pos2::new(self.pos[0], self.pos[1])
    }

    pub fn size2(&self) -> Vec2 {
        Vec2::new(self.size[0], self.size[1])
    }
}

/// All floating debug windows + master visibility.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DebugUiLayout {
    /// Master switch: when false, the host should skip drawing debug windows.
    /// Flip this from your own input binding — the kit does not register keys.
    #[serde(default = "default_true")]
    pub ui_visible: bool,
    #[serde(default)]
    pub windows: BTreeMap<String, WindowLayout>,
}

fn default_true() -> bool {
    true
}

impl Default for DebugUiLayout {
    fn default() -> Self {
        Self {
            ui_visible: true,
            windows: BTreeMap::new(),
        }
    }
}

impl DebugUiLayout {
    /// Ensure an entry exists with the given defaults (first run).
    pub fn entry_or_insert(&mut self, id: &str, default: WindowLayout) -> &mut WindowLayout {
        self.windows.entry(id.to_owned()).or_insert(default)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut WindowLayout> {
        self.windows.get_mut(id)
    }

    pub fn get(&self, id: &str) -> Option<&WindowLayout> {
        self.windows.get(id)
    }
}

/// Load / save [`DebugUiLayout`] and track dirty state.
pub struct LayoutStore {
    path: PathBuf,
    pub layout: DebugUiLayout,
    dirty: bool,
    /// Last time the in-memory layout changed (dirty was set).
    /// Disk flush waits until this has been idle for [`Self::SAVE_IDLE`].
    last_change: Instant,
    /// Parent dir already ensured via `create_dir_all`.
    dir_ensured: bool,
    /// After a write failure, skip retries until this instant (backoff).
    save_backoff_until: Option<Instant>,
    /// Per-window: still need to push JSON → egui memory once.
    pending_seed: BTreeMap<String, bool>,
    /// Bumped on rearrange so egui Area/Resize ids are fresh (new geometry applies).
    seed_generation: u64,
}

impl LayoutStore {
    /// Prefer `<exe_dir>/egui_debug_kit_layout.json`, else CWD.
    pub fn default_path() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("egui_debug_kit_layout.json")))
            .unwrap_or_else(|| PathBuf::from("egui_debug_kit_layout.json"))
    }

    pub fn load_or_default() -> Self {
        Self::load_or_default_at(Self::default_path())
    }

    pub fn load_or_default_at(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let layout: DebugUiLayout = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let pending_seed = layout
            .windows
            .keys()
            .map(|k| (k.clone(), true))
            .collect();
        Self {
            path,
            layout,
            dirty: false,
            last_change: Instant::now(),
            dir_ensured: false,
            save_backoff_until: None,
            pending_seed,
            seed_generation: 0,
        }
    }

    /// Stable egui [`Id`] for a window (includes rearrange generation).
    pub fn window_id(&self, id_str: &str) -> Id {
        Id::new(id_str).with(self.seed_generation)
    }

    pub fn seed_generation(&self) -> u64 {
        self.seed_generation
    }

    /// Reset listed windows to the given defaults: open, expanded, staggered geometry.
    /// Bumps [`Self::seed_generation`] so egui forgets old Area/Resize state, marks dirty,
    /// and optionally writes JSON immediately.
    pub fn reset_windows(&mut self, defaults: &[(&str, WindowLayout)], save: bool) {
        self.layout.ui_visible = true;
        for (id, layout) in defaults {
            self.layout.windows.insert((*id).to_owned(), layout.clone());
            self.pending_seed.insert((*id).to_owned(), true);
        }
        self.seed_generation = self.seed_generation.wrapping_add(1);
        self.dirty = true;
        self.last_change = Instant::now();
        if save {
            self.save_if_needed(true);
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_change = Instant::now();
    }

    /// Register a window id with defaults if missing; mark for seed if new.
    pub fn ensure(&mut self, id: &str, default: WindowLayout) {
        if !self.layout.windows.contains_key(id) {
            self.layout.windows.insert(id.to_owned(), default);
            self.pending_seed.insert(id.to_owned(), true);
            self.dirty = true;
            self.last_change = Instant::now();
        } else if !self.pending_seed.contains_key(id) {
            // Loaded from disk — need one-shot seed into egui.
            self.pending_seed.insert(id.to_owned(), true);
        }
    }

    pub fn needs_seed(&self, id: &str) -> bool {
        self.pending_seed.get(id).copied().unwrap_or(false)
    }

    pub fn clear_seed(&mut self, id: &str) {
        self.pending_seed.insert(id.to_owned(), false);
    }

    /// Clear one-shot seeds so `current_pos` from JSON is not re-applied.
    pub fn clear_all_seeds(&mut self) {
        for v in self.pending_seed.values_mut() {
            *v = false;
        }
    }

    /// Apply collapsed state into egui memory before `Window::show` (one-shot).
    ///
    /// Position is applied by the caller via `Window::current_pos` when
    /// [`Self::needs_seed`] is true; then call [`Self::clear_seed`].
    pub fn seed_into_egui(&mut self, ctx: &Context, id_str: &str) {
        if !self.needs_seed(id_str) {
            return;
        }
        let Some(layout) = self.layout.windows.get(id_str).cloned() else {
            return;
        };
        let id = self.window_id(id_str);
        let mut collapsing =
            CollapsingState::load_with_default_open(ctx, id.with("collapsing"), !layout.collapsed);
        collapsing.set_open(!layout.collapsed);
        collapsing.store(ctx);
    }

    /// After `Window::show`, copy egui Area / collapsing state back into the store.
    pub fn harvest(&mut self, ctx: &Context, id_str: &str) {
        // While a seed is pending, store pos is authoritative.
        // Do not let a stale/empty Area clobber the store the same frame.
        if self.needs_seed(id_str) {
            return;
        }
        let id = self.window_id(id_str);
        // Skip mid-drag: in-memory Area already tracks via current_pos; avoid
        // marking dirty every frame. One harvest on pointer release captures final pos.
        if is_debug_window_title_dragging(ctx, id) {
            return;
        }
        let Some(layout) = self.layout.windows.get_mut(id_str) else {
            return;
        };
        let mut changed = false;

        if let Some(area) = AreaState::load(ctx, id) {
            let p = area.left_top_pos();
            if (layout.pos[0] - p.x).abs() > 0.5 || (layout.pos[1] - p.y).abs() > 0.5 {
                layout.pos = [p.x, p.y];
                changed = true;
            }
            if let Some(sz) = area.size {
                // Never persist collapsed chrome size (often ~title-bar tall / few px).
                // That would permanently shrink windows on expand.
                if layout.collapsed {
                    if sz.x >= 160.0 && (layout.size[0] - sz.x).abs() > 0.5 {
                        layout.size[0] = sz.x;
                        changed = true;
                    }
                    // keep layout.size[1] (full expanded height)
                } else if sz.x >= 80.0 && sz.y >= 80.0 {
                    if (layout.size[0] - sz.x).abs() > 0.5 || (layout.size[1] - sz.y).abs() > 0.5 {
                        layout.size = [sz.x, sz.y];
                        changed = true;
                    }
                }
            }
        }

        // Collapsed is owned by the custom title-bar chevron (not egui CollapsingState).

        if changed {
            self.dirty = true;
            self.last_change = Instant::now();
        }
    }

    /// How long the layout must stay unchanged before flushing to disk.
    /// Avoids sync JSON writes on the UI thread during continuous drag/resize.
    pub const SAVE_IDLE: Duration = Duration::from_millis(1500);

    /// Write JSON if dirty.
    ///
    /// - `force == false`: save-on-idle — only after [`Self::SAVE_IDLE`] since the
    ///   last in-memory change (harvest / `mark_dirty`). Safe during drag.
    /// - `force == true`: flush immediately (exit, `save_now`, rearrange).
    ///
    /// Failed writes keep `dirty` and apply a short backoff so we do not hammer
    /// the filesystem every frame.
    pub fn save_if_needed(&mut self, force: bool) {
        if !self.dirty {
            return;
        }
        if !force {
            if self.last_change.elapsed() < Self::SAVE_IDLE {
                return;
            }
            if let Some(until) = self.save_backoff_until {
                if Instant::now() < until {
                    return;
                }
            }
        }
        self.flush_to_disk();
    }

    fn flush_to_disk(&mut self) {
        if !self.dir_ensured {
            if let Some(parent) = self.path.parent() {
                if !parent.as_os_str().is_empty() {
                    if std::fs::create_dir_all(parent).is_ok() {
                        self.dir_ensured = true;
                    }
                } else {
                    self.dir_ensured = true;
                }
            } else {
                self.dir_ensured = true;
            }
        }
        match serde_json::to_string(&self.layout) {
            Ok(s) => {
                match std::fs::write(&self.path, s) {
                    Ok(()) => {
                        self.dirty = false;
                        self.save_backoff_until = None;
                    }
                    Err(_) => {
                        // Keep dirty; back off so we do not retry every frame.
                        self.save_backoff_until =
                            Some(Instant::now() + Duration::from_secs(2));
                    }
                }
            }
            Err(_) => {
                self.save_backoff_until = Some(Instant::now() + Duration::from_secs(2));
            }
        }
    }

    pub fn save_now(&mut self) {
        self.dirty = true;
        self.last_change = Instant::now();
        self.save_if_needed(true);
    }

    /// Test helper: whether a flush is pending.
    #[cfg(test)]
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
}

/// Id suffix for the custom title-bar drag widget (must match [`show_debug_window`]).
const TITLE_DRAG_ID: &str = "__dbg_title_drag";

/// Temp-data key: last frame's title-bar drag hit rect.
fn title_drag_rect_key(window_id: Id) -> Id {
    window_id.with("__dbg_title_drag_rect")
}

/// Temp-data key: active title drag session `(pivot_at_start, pointer_at_start)`.
fn title_drag_session_key(window_id: Id) -> Id {
    window_id.with("__dbg_title_drag_sess")
}

type TitleDragSession = (Pos2, Pos2);

/// True while the custom title bar of this debug window is being dragged.
pub fn is_debug_window_title_dragging(ctx: &Context, window_id: Id) -> bool {
    ctx.data(|d| d.get_temp::<TitleDragSession>(title_drag_session_key(window_id)))
        .is_some()
}

/// Same-frame title-bar drag position (public Area APIs only).
///
/// Stock egui `WindowDrag::TitleBar` applies movement from **last frame's**
/// `read_response` + this frame's `pointer.delta()`. That drops the press-frame
/// delta and leaves the window ~1 frame behind the cursor for the whole gesture
/// ("跟手慢半拍").
///
/// Stock `Area` movable drag avoids that by interacting at `Area::begin` and
/// setting `pivot = pivot_at_start + total_drag_delta` in the **same** frame
/// (`create_widget` is crate-private). We mirror that with a stored title rect
/// + drag session and `Window::current_pos`.
///
/// egui 0.36 forces [`egui::WindowDrag::Anywhere`] when `.title_bar(false)` unless
/// the window is `.movable(false)` — we keep movable off and drive position here.
fn title_bar_drag_pos(ctx: &Context, window_id: Id, fallback: Pos2) -> Option<Pos2> {
    let sess_key = title_drag_session_key(window_id);
    let rect_key = title_drag_rect_key(window_id);
    let layer = egui::LayerId::new(egui::Order::Middle, window_id);

    let (pointer_pos, primary_down, primary_pressed) = ctx.input(|i| {
        (
            i.pointer.interact_pos(),
            i.pointer.primary_down(),
            i.pointer.primary_pressed(),
        )
    });

    let mut session: Option<TitleDragSession> = ctx.data(|d| d.get_temp(sess_key));

    if !primary_down {
        if session.take().is_some() {
            ctx.data_mut(|d| {
                d.remove::<TitleDragSession>(sess_key);
            });
        }
        return None;
    }

    if session.is_none() && primary_pressed {
        if let (Some(rect), Some(pos)) = (
            ctx.data(|d| d.get_temp::<egui::Rect>(rect_key)),
            pointer_pos,
        ) {
            if rect.contains(pos) && ctx.layer_id_at(pos) == Some(layer) {
                let pivot = AreaState::load(ctx, window_id)
                    .map(|s| s.left_top_pos())
                    .unwrap_or(fallback);
                session = Some((pivot, pos));
                ctx.data_mut(|d| d.insert_temp(sess_key, (pivot, pos)));
            }
        }
    }

    let Some((pivot_at_start, pointer_at_start)) = session else {
        return None;
    };
    let Some(pos) = pointer_pos else {
        return None;
    };

    ctx.request_repaint();
    // Area is not movable, so bring layer forward ourselves while dragging.
    ctx.move_to_top(layer);
    Some(pivot_at_start + (pos - pointer_at_start))
}

/// Line-style collapse chevron: `›` when collapsed, `v` when expanded (stroked).
fn collapse_chevron(ui: &mut egui::Ui, expanded: bool) -> egui::Response {
    let t = crate::default_theme();
    let size = egui::vec2(14.0, 14.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let stroke = egui::Stroke::new(
        1.25,
        if resp.hovered() {
            t.text_bright
        } else {
            t.text_muted
        },
    );
    let c = rect.center();
    if expanded {
        // v
        ui.painter().line_segment(
            [c + egui::vec2(-4.0, -2.0), c + egui::vec2(0.0, 3.0)],
            stroke,
        );
        ui.painter().line_segment(
            [c + egui::vec2(0.0, 3.0), c + egui::vec2(4.0, -2.0)],
            stroke,
        );
    } else {
        // ›
        ui.painter().line_segment(
            [c + egui::vec2(-2.0, -4.0), c + egui::vec2(3.0, 0.0)],
            stroke,
        );
        ui.painter().line_segment(
            [c + egui::vec2(3.0, 0.0), c + egui::vec2(-2.0, 4.0)],
            stroke,
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Match egui's stock window close button (`window.rs::close_button`).
fn title_close_button(ui: &mut egui::Ui) -> egui::Response {
    let size = egui::vec2(ui.spacing().icon_width, ui.spacing().icon_width);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), "Close window")
    });
    let visuals = ui.style().interact(&response);
    let rect = rect.shrink(2.0).expand(visuals.expansion);
    let stroke = visuals.fg_stroke;
    ui.painter()
        .line_segment([rect.left_top(), rect.right_bottom()], stroke);
    ui.painter()
        .line_segment([rect.right_top(), rect.left_bottom()], stroke);
    response
}

/// Floating debug window with custom title bar:
/// left stroked chevron + **left-aligned** title, close ✕ on the right.
///
/// Uses `.title_bar(false).movable(false)` so egui does not draw the stock title
/// and does **not** fall back to [`egui::WindowDrag::Anywhere`] (whole-window drag).
/// Move is title-bar-only via a same-frame drag session + `current_pos` (see
/// [`title_bar_drag_pos`]). The title strip keeps the default arrow cursor.
///
/// Collapse must NOT rely on `resizable(false)` alone: egui `Resize::end` with
/// `with_stroke(false)` (Window always does this) sets the Area size to
/// `last_content_size` on both axes. Omitting the body then shrinks the window
/// to a few pixels (fresh Resize + empty content). Instead we:
/// - keep Resize `desired_size` at the stored full size
/// - while collapsed, claim full stored width and only title-bar height
/// - on seed / expand, force Resize back to the stored full size
pub fn show_debug_window(
    ctx: &Context,
    title: &str,
    id: Id,
    open: &mut bool,
    collapsed: &mut bool,
    pos: Pos2,
    size: Vec2,
    needs_seed: bool,
    add_body: impl FnOnce(&mut egui::Ui),
) {
    if !*open {
        return;
    }

    let t = crate::default_theme();
    let mut want_close = false;
    // Full stored size for Resize defaults — never the collapsed chrome height.
    let full_size = egui::vec2(size.x.max(160.0), size.y.max(100.0));

    // One-shot: expand click happens inside `show` after the Window builder ran,
    // so restore full size on the next frame.
    let force_key = id.with("dbg_force_full_size");
    let force_full_size = needs_seed
        || ctx.data(|d| d.get_temp::<bool>(force_key).unwrap_or(false));
    if force_full_size {
        ctx.data_mut(|d| {
            d.insert_temp(force_key, false);
        });
    }

    // Do not use Window::open — close is handled by our title-bar ✕ (avoids borrow clash).
    let mut win = egui::Window::new(title)
        .id(id)
        .title_bar(false)
        // Critical: without this, title_bar(false) forces WindowDrag::Anywhere
        // (Sense::DRAG over the whole Area) — much heavier than stock egui.rs demos.
        .movable(false)
        .collapsible(false)
        // Hide resize grips while collapsed only. Do not treat this as shrink-to-content:
        // Window already sets Resize to resizable(false); Area size follows content.
        // With movable(false) + LEFT_TOP pivot, egui still allows right/bottom resize.
        .resizable(!*collapsed)
        .default_pos(pos)
        .default_size(full_size)
        .min_size(egui::vec2(120.0, 40.0));

    if *collapsed {
        // Keep desired width = stored full width so the title-bar strip is not a chip.
        // Do NOT clamp max_height to chrome height — that would crush desired_size.y.
        win = win.min_width(full_size.x);
    }

    if force_full_size {
        // `default_size` only applies when Resize State is first created; re-seed via min_size.
        win = win.min_size(full_size);
    }

    if needs_seed {
        win = win.current_pos(pos);
    } else if let Some(drag_pos) = title_bar_drag_pos(ctx, id, pos) {
        win = win.current_pos(drag_pos);
    }

    win.show(ctx, |ui| {
        // Match stock egui title_ui: claim available width so Area keeps full width.
        let avail_w = ui.available_width();

        // Custom header — slight inner padding; drag only between chevron and close.
        let header_h = ui.spacing().interact_size.y.max(18.0);
        let mut chevron_right = 0.0_f32;
        let mut close_left = f32::INFINITY;
        let mut header_rect = egui::Rect::NOTHING;

        ui.horizontal(|ui| {
            ui.set_min_width(avail_w);
            ui.set_min_height(header_h);
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_space(2.0);

            let chevron = collapse_chevron(ui, !*collapsed);
            chevron_right = chevron.rect.right();
            if chevron.clicked() {
                let expanding = *collapsed;
                *collapsed = !*collapsed;
                if expanding {
                    // Builder already ran this frame as collapsed; restore next frame.
                    ui.ctx().data_mut(|d| d.insert_temp(force_key, true));
                    ui.ctx().request_repaint();
                }
            }

            ui.add(
                egui::Label::new(
                    egui::RichText::new(title)
                        .color(t.text_bright)
                        .strong(),
                )
                .selectable(false),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(2.0);
                let close = title_close_button(ui);
                close_left = close.rect.left();
                if close.clicked() {
                    want_close = true;
                }
            });

            header_rect = ui.min_rect();
        });

        // Title-bar-only drag hit target (excludes chevron / close).
        // Store rect for next frame's same-frame session in `title_bar_drag_pos`.
        // Register Sense::drag so egui owns the pointer; do NOT change the cursor
        // (no Grab / Grabbing / Move — keep the default arrow).
        if header_rect.is_positive() {
            let mut drag_rect = header_rect;
            drag_rect.min.x = chevron_right.max(header_rect.min.x);
            drag_rect.max.x = close_left.min(header_rect.max.x);
            if drag_rect.width() > 4.0 {
                let _drag = ui.interact(
                    drag_rect,
                    id.with(TITLE_DRAG_ID),
                    egui::Sense::drag(),
                );
                ui.ctx().data_mut(|d| {
                    d.insert_temp(title_drag_rect_key(id), drag_rect);
                });
            } else {
                ui.ctx().data_mut(|d| {
                    d.remove::<egui::Rect>(title_drag_rect_key(id));
                });
            }
        }

        // Underline under title
        let full = ui.max_rect();
        let y = ui.cursor().top();
        ui.painter().hline(
            full.x_range(),
            y,
            egui::Stroke::new(1.0, t.border_subtle),
        );
        ui.add_space(t.space_lg);

        if *collapsed {
            // Title-bar strip: full desired width, natural chrome height (not full body).
            ui.expand_to_include_x(ui.max_rect().right());
        } else {
            add_body(ui);
            if force_full_size {
                // Make Area match Resize desired_size (stored full outer size, minus frame).
                ui.expand_to_include_rect(ui.max_rect());
            }
        }
    });

    if want_close {
        *open = false;
    }
}


/// Deprecated alias builder — prefer [`show_debug_window`].
pub fn debug_window<'a>(
    title: impl Into<egui::WidgetText>,
    id: Id,
    open: &'a mut bool,
    pos: Pos2,
    size: Vec2,
    collapsed: bool,
    needs_seed: bool,
) -> egui::Window<'a> {
    let mut win = egui::Window::new(title)
        .id(id)
        .open(open)
        .title_bar(false)
        .collapsible(false)
        .resizable(true)
        .default_pos(pos)
        .default_size(size)
        .default_open(!collapsed);
    if needs_seed {
        win = win.current_pos(pos);
    }
    win
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    fn temp_layout_path(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "egui_dbg_kit_{}_{}",
            tag,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("layout.json")
    }

    #[test]
    fn dirty_harvest_does_not_write_until_idle() {
        let path = temp_layout_path("idle");
        let mut store = LayoutStore::load_or_default_at(&path);

        // Simulate continuous drag: mark dirty repeatedly while calling save_if_needed.
        for _ in 0..6 {
            store.mark_dirty();
            store.save_if_needed(false);
            assert!(
                !path.exists(),
                "disk write must not happen while changes keep arriving"
            );
            thread::sleep(Duration::from_millis(40));
        }
        assert!(store.is_dirty());

        // Stop changing; wait past SAVE_IDLE, then flush.
        thread::sleep(LayoutStore::SAVE_IDLE + Duration::from_millis(80));
        store.save_if_needed(false);
        assert!(path.exists(), "should flush after idle debounce");
        assert!(!store.is_dirty());

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn save_now_writes_immediately_without_waiting_idle() {
        let path = temp_layout_path("force");
        let mut store = LayoutStore::load_or_default_at(&path);
        store.mark_dirty();
        store.save_now();
        assert!(path.exists(), "save_now must flush immediately");
        assert!(!store.is_dirty());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn compact_json_not_pretty() {
        let path = temp_layout_path("compact");
        let mut store = LayoutStore::load_or_default_at(&path);
        store.ensure(
            "w",
            WindowLayout::new(true, Pos2::new(1.0, 2.0), Vec2::new(100.0, 80.0)),
        );
        store.save_now();
        let s = std::fs::read_to_string(&path).unwrap();
        assert!(!s.contains('\n') || s.lines().count() == 1, "expected compact JSON, got:\n{s}");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}

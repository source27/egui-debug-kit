# egui_debug_kit Tutorial

> 中文版：[TUTORIAL_CN.md](TUTORIAL_CN.md) · Project README: [../README.md](../README.md)

Complete guide for integrating the kit into a game engine or tool, with copy-pasteable Rust snippets for every major widget.

---

## Table of contents

1. [Setup](#1-setup)
2. [Theme and CJK fonts](#2-theme-and-cjk-fonts)
3. [Floating debug windows](#3-floating-debug-windows)
4. [Visibility](#4-visibility)
5. [Minimal engine frame](#5-minimal-engine-frame)
6. [Widgets](#6-widgets)
7. [Common pitfalls](#7-common-pitfalls)
8. [Runnable examples](#8-runnable-examples)

---

## 1. Setup

### Path dependency (engine already has egui)

Disable the default `demo` feature so `eframe` is **not** pulled in:

```toml
[dependencies]
egui = "0.36"  # must match this crate
egui_debug_kit = { path = "../egui-debug-kit", default-features = false }
```

### Local demo / gallery

```bash
cargo run --bin demo
cargo run --example minimal_panel --features demo
```

The library itself depends only on **egui + serde**. `eframe` (glow) is optional behind feature `demo`.

---

## 2. Theme and CJK fonts

Call once at startup (or every frame — idempotent enough for debug use):

```rust
use egui_debug_kit::{apply_theme, apply_theme_with, default_theme, install_cjk_fonts};

fn setup(ctx: &egui::Context) {
    let _loaded = install_cjk_fonts(ctx); // Option<PathBuf> — None if no CJK font found
    apply_theme(ctx);

    // Or customize:
    // let mut t = default_theme();
    // t.accent = egui::Color32::from_rgb(0x4f, 0xc1, 0xff);
    // apply_theme_with(ctx, &t);
}
```

`EditorTheme` is a type alias of `DebugTheme`.

---

## 3. Floating debug windows

### Types

- `WindowLayout` — per-window `open`, `collapsed`, `pos`, `size`
- `DebugUiLayout` — `ui_visible` + map of windows
- `LayoutStore` — load/save JSON, seed/harvest egui Area state

Default JSON path: `<exe_dir>/egui_debug_kit_layout.json`, else CWD.

### Real `show_debug_window` API

```rust
pub fn show_debug_window(
    ctx: &egui::Context,
    title: &str,
    id: egui::Id,
    open: &mut bool,
    collapsed: &mut bool,
    pos: egui::Pos2,
    size: egui::Vec2,
    needs_seed: bool,
    add_body: impl FnOnce(&mut egui::Ui),
);
```

Typical per-frame pattern (same as the demo):

```rust
use egui::{Pos2, Vec2};
use egui_debug_kit::{show_debug_window, LayoutStore, WindowLayout};

const ID: &str = "my_game/inspector";

fn draw_inspector(ctx: &egui::Context, store: &mut LayoutStore) {
    store.ensure(
        ID,
        WindowLayout::new(true, Pos2::new(16.0, 36.0), Vec2::new(320.0, 480.0)),
    );

    let (mut open, pos, size, mut collapsed, needs_seed) = {
        let w = store.layout.windows.get(ID).unwrap();
        (w.open, w.pos2(), w.size2(), w.collapsed, store.needs_seed(ID))
    };
    store.seed_into_egui(ctx, ID);

    show_debug_window(
        ctx,
        "Inspector",
        store.window_id(ID),
        &mut open,
        &mut collapsed,
        pos,
        size,
        needs_seed,
        |ui| {
            ui.label("Hello debug");
        },
    );

    if needs_seed {
        store.clear_seed(ID);
    }
    let mut dirty = false;
    if let Some(w) = store.layout.windows.get_mut(ID) {
        if w.open != open {
            w.open = open;
            dirty = true;
        }
        if w.collapsed != collapsed {
            w.collapsed = collapsed;
            dirty = true;
        }
    }
    if dirty {
        store.mark_dirty();
    }
    store.harvest(ctx, ID);
}
```

`LayoutStore::reset_windows` restores defaults and bumps Area ids so geometry re-seeds cleanly.

---

## 4. Visibility

The kit only exposes `DebugUiLayout::ui_visible` (persisted). It **does not register hotkeys**. Bind keys/menus in your engine and flip the flag. The demo uses `` ` `` / F1 as a sample only.

```rust
// Host-owned binding (sample keys — pick your own in production)
let toggle = ctx.input(|i| {
    i.key_pressed(egui::Key::Backtick) || i.key_pressed(egui::Key::F1)
});
if toggle {
    store.layout.ui_visible = !store.layout.ui_visible;
    store.mark_dirty();
}
if !store.layout.ui_visible {
    // skip drawing windows; still call show_toasts / save if needed
}
```

---

## 5. Minimal engine frame

egui `Context` only — **no eframe required** in the engine:

```rust
use egui_debug_kit::{apply_theme, show_toasts, LayoutStore};

struct DebugUi {
    store: LayoutStore,
}

impl DebugUi {
    fn new() -> Self {
        Self {
            store: LayoutStore::load_or_default(),
        }
    }

    /// Call once after creating egui Context.
    fn setup(ctx: &egui::Context) {
        let _ = egui_debug_kit::install_cjk_fonts(ctx);
        apply_theme(ctx);
    }

    /// Call every frame after egui begin / before end.
    fn frame(&mut self, ctx: &egui::Context) {
        apply_theme(ctx);
        // Engine binds its own keys and flips ui_visible
        let toggle = ctx.input(|i| {
            i.key_pressed(egui::Key::Backtick) || i.key_pressed(egui::Key::F1)
        });
        if toggle {
            self.store.layout.ui_visible = !self.store.layout.ui_visible;
            self.store.mark_dirty();
        }
        if self.store.layout.ui_visible {
            // draw_inspector(ctx, &mut self.store);
        }
        show_toasts(ctx);
        self.store.save_if_needed(false);
    }

    fn shutdown(&mut self) {
        self.store.save_now();
    }
}
```

For a windowed smoke test, see [`examples/minimal_panel.rs`](../examples/minimal_panel.rs).

---

## 6. Widgets

Assume `ui: &mut egui::Ui` and `ctx: &egui::Context` unless noted. Import from `egui_debug_kit::*`.

### Buttons

```rust
if primary_button(ui, "Apply", true).clicked() { /* ... */ }
if secondary_button(ui, "Cancel", true).clicked() { /* ... */ }
let _ = ghost_button(ui, "Ghost", true);
let _ = danger_button(ui, "Delete", true);
let _ = primary_button(ui, "Disabled", false); // dimmed
```

### Tabs

```rust
let mut tab = 0usize;
tabs(ui, &["Basic", "Input", "Misc"], &mut tab);
match tab {
    0 => { /* basic */ }
    1 => { /* input */ }
    _ => { /* misc */ }
}
```

### Text / search

```rust
let mut name = String::from("Player");
let mut notes = String::from("line1\nline2");
let mut query = String::new();

text_field(ui, &mut name, true);
text_field(ui, &mut name, false); // disabled (dimmed)
multiline(ui, &mut notes, 3, true);
search_field(ui, &mut query);
```

### Combo (plain vs filter)

- ≤ `MAX_PLAIN` (8): plain list
- > 8: filter TextEdit + scroll
- Popup width matches the trigger; hover uses Inside stroke

```rust
let mut idx = 0usize;
let few = ["A", "B", "C"];
combo(ui, "combo_few", &mut idx, &few, true);

let mut many_idx = 0usize;
let many: Vec<&str> = (0..20).map(|i| {
    // leak/static in real code, or keep owned Vec<String> + map to &str
    Box::leak(format!("Item {i}").into_boxed_str()) as &str
}).collect();
combo(ui, "combo_many", &mut many_idx, &many, true);
```

Prefer keeping an owned `Vec<String>` and building `&[&str]` each frame:

```rust
let options: Vec<String> = (0..20).map(|i| format!("Item {i}")).collect();
let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
combo(ui, "combo_owned", &mut many_idx, &refs, true);
```

### Slider

```rust
let mut t = 0.5_f32;
slider_f32(ui, &mut t, 0.0..=1.0, true);
```

### Drag `f32` (scrub)

```rust
let mut metal = 0.2_f32;
drag_f32(ui, &mut metal, DragF32Options {
    speed: 0.01,
    min: 0.0,
    max: 1.0,
    decimals: Some(3),
    show_bar: true,
    ..Default::default()
});
// Shift = fine, Alt = coarse (×10)
```

### Vector3 / size / color

```rust
let mut pos = Vec3::new(1.0, 2.0, -3.0);
vec3_field(ui, &mut pos, 0.1);

let mut w = 1920.0_f32;
let mut h = 1080.0_f32;
let mut locked = true;
size_field(ui, &mut w, &mut h, &mut locked);

let mut color = egui::Color32::from_rgb(0x4f, 0xc1, 0xff);
color_edit(ui, &mut color);
```

### Toggle / checkbox / radio

```rust
let mut on = true;
toggle_row(ui, "Cast shadows", &mut on);

let mut a = true;
let mut b = false;
checkbox_row(ui, "Flag A", &mut a, true);
checkbox_row(ui, "Flag B", &mut b, true);

let mut radio = 0usize;
if radio_row(ui, "Mode A", radio == 0, true).clicked() { radio = 0; }
if radio_row(ui, "Mode B", radio == 1, true).clicked() { radio = 1; }
```

### Tree / toolbar / separator / labels

```rust
let mut root_open = true;
let mut child_open = false;
tree_node(ui, "tree_root", "Root", &mut root_open, |ui| {
    tree_node(ui, "tree_child", "Child", &mut child_open, |ui| {
        ui.label("leaf");
    });
});

toolbar(ui, |ui| {
    let _ = primary_button(ui, "Play", true);
    let _ = secondary_button(ui, "Pause", true);
});

separator(ui);
label_muted(ui, "hint text");
accent_label(ui, "accent");
```

### Field row / foldout

```rust
foldout_section(ui, "Transform", true, |ui| {
    field_row(ui, "Position", |ui| {
        let mut p = Vec3::default();
        vec3_field(ui, &mut p, 0.1);
    });
});
```

### Dialogs (modal)

Keep `bool` open flags; call every frame while open. Returns `true` the frame OK is pressed.

```rust
let mut dlg_confirm = false;
let mut dlg_alert = false;
let mut dlg_danger = false;
let mut dlg_prompt = false;
let mut prompt_text = String::from("new name");

if primary_button(ui, "Confirm…", true).clicked() { dlg_confirm = true; }
if primary_button(ui, "Alert…", true).clicked() { dlg_alert = true; }
if danger_button(ui, "Danger…", true).clicked() { dlg_danger = true; }
if primary_button(ui, "Prompt…", true).clicked() { dlg_prompt = true; }

if confirm(ctx, &mut dlg_confirm, "Confirm", "Apply changes?") {
    // OK
}
if alert(ctx, &mut dlg_alert, "Notice", "Done.") {
    // closed via OK
}
if danger_confirm(ctx, &mut dlg_danger, "Delete?", "This cannot be undone.") {
    // OK (danger button)
}
if prompt(ctx, &mut dlg_prompt, "Rename", "Enter name:", &mut prompt_text) {
    // OK — prompt_text holds value
}
```

Backdrop / Esc closes without OK (`false`). Uses `egui::Modal`.

### Toast

Push anytime; **must** call `show_toasts(ctx)` once per frame:

```rust
if primary_button(ui, "Reload", true).clicked() {
    toast_success(ctx, "Code reloaded");
    // toast(ctx, "info");
    // toast_error(ctx, "failed");
    // toast_kind(ctx, ToastKind::Info, "…");
}
show_toasts(ctx); // bottom-right stack, ~2.5s fade, click to dismiss
```

### Context menu / tooltip

```rust
let resp = ui.label("Right-click me");
context_menu(&resp, |ui| {
    menu_label(ui, "Actions");
    menu_separator(ui);
    if menu_item(ui, "Copy").clicked() { /* ... */ }
    if menu_item_enabled(ui, "Paste", false).clicked() { /* disabled */ }
});

let r = primary_button(ui, "Hover", true);
tooltip(r, "Short help text");
```

### Progress / spinner / stepper / hotkey bar

```rust
progress_bar(ui, 0.35);
progress_bar_ex(ui, 0.8, false);
spinner(ui);
spinner_with_label(ui, "Loading…");

let mut step_f = 1.0_f32;
let mut step_i = 4_i32;
stepper_f32(ui, &mut step_f, 0.5, 0.0..=10.0, true);
stepper_i32(ui, &mut step_i, 1, 0..=16, true);

hotkey_bar(ui, &[
    ("Ctrl+S", "Save"),
    ("`", "Toggle UI"),
    ("F1", "Toggle UI"),
]);
```

### Status chip

```rust
status_chip(ui, StatusKind::Ready);
status_chip(ui, StatusKind::Warn);
status_chip(ui, StatusKind::Error);
```

---

## 7. Common pitfalls

| Issue | Fix |
|-------|-----|
| Combo popup much wider than trigger | Kit clamps popup to trigger width + Inside stroke; update to latest kit |
| Hover stroke grows layout | Kit paints **Inside** strokes; avoid raw egui expansion on custom chrome |
| Dialogs not blocking | Use kit `confirm` / `alert` / … (modal). Keep calling while `open` |
| Toast never appears | Forgot `show_toasts(ctx)` this frame |
| Toast vanishes immediately | Host lives in `Context` temp data — call `show_toasts` every frame after push |
| Window jumps / wrong size after collapse | Always `harvest` after show; do not persist collapsed chrome height as full size (kit handles this) |
| Layout not restoring | Call `ensure` + `seed_into_egui` + `clear_seed` after seed; use `store.window_id(id)` |
| CJK tofu boxes | Call `install_cjk_fonts` before first paint; ensure a system CJK font exists |
| Engine pulls eframe | Use `default-features = false` |

---

## 8. Runnable examples

| Path | What |
|------|------|
| [`examples/minimal_panel.rs`](../examples/minimal_panel.rs) | Small eframe (glow) app: theme, one window, toast, hotkey |
| [`docs/examples/`](examples/) | Reference snippets (not a Cargo target) |
| `cargo run --bin demo` | Full gallery |

```bash
cargo run --example minimal_panel --features demo
cargo build --bin demo
```

# egui_debug_kit

> 中文版：[README_CN.md](README_CN.md)

Reusable **dark egui widgets** and floating-window helpers for in-game / developer debug panels.

![egui_debug_kit demo — Widget Gallery](docs/images/demo.png)

| | |
|---|---|
| Crate | `egui_debug_kit` **0.1.0** |
| egui | **0.36** |
| License | [MIT](LICENSE) |
| MSRV | rustc ≥ **1.95** |

---

## Features

- Dark inspector theme: square corners (`radius = 0`) and compact spacing
- Numeric scrubbing (Shift = fine, Alt = coarse), per-axis Vector3, color swatch, toggle switch
- Widgets: buttons, tabs, text fields, combo (≤8 plain / >8 filter + scroll), slider, tree, toolbar, dialogs, toast, context menu, tooltip, progress / spinner, stepper, hotkey bar, and more
- Floating-window layout persistence (position / size / open / collapsed)
- Optional master visibility flag `ui_visible` (host binds keys) — see [Visibility](#visibility)
- Library depends on **egui** (+ serde) only; `eframe` (glow) is optional and used by the demo binary

---

## Requirements

| Item | Requirement |
|------|-------------|
| Rust | ≥ 1.95 (`rust-version` in `Cargo.toml`) |
| egui | 0.36 (must match this crate) |
| OS | Linux / Windows / macOS (demo uses eframe glow) |
| CJK fonts | Optional; `install_cjk_fonts` probes common system CJK fonts |

The demo uses the **glow** backend on purpose (avoids eframe’s default wgpu / `windows` crate mismatch on Windows).

---

## Install

With an existing egui integration (recommended — do not pull `eframe` into the engine):

```toml
[dependencies]
egui = "0.36"  # must match this crate
egui_debug_kit = { path = "../egui-debug-kit", default-features = false }
```

To build the local gallery / examples, keep the default `demo` feature (optional `eframe` with glow).

---

## Quick start

```bash
cd egui-debug-kit
cargo run --bin demo
# or
cargo run --release --bin demo
```

Window title: `egui Debug Kit`. Floating windows: Widget Gallery / Inspector / Stats / Console. Solid `CentralPanel` background — no docked sidebars.

Minimal runnable example:

```bash
cargo run --example minimal_panel --features demo
```

---

## Documentation

| Doc | Description |
|-----|-------------|
| [docs/TUTORIAL.md](docs/TUTORIAL.md) | Full English tutorial + copy-paste snippets |
| [docs/TUTORIAL_CN.md](docs/TUTORIAL_CN.md) | 完整中文教程 |
| [docs/examples/](docs/examples/) | Standalone reference snippets |
| [examples/minimal_panel.rs](examples/minimal_panel.rs) | Runnable eframe (glow) minimal panel |
| [tokens.json](tokens.json) | Design tokens |
| [interactions.md](interactions.md) | Interaction notes (Chinese) |

---

## Usage

### Theme + floating window

`show_debug_window` takes layout fields explicitly (open / collapsed / pos / size / seed):

```rust
use egui::{Pos2, Vec2};
use egui_debug_kit::{
    apply_theme, install_cjk_fonts, show_debug_window, show_toasts,
    LayoutStore, WindowLayout,
};

fn setup(ctx: &egui::Context) {
    let _ = install_cjk_fonts(ctx); // optional CJK
    apply_theme(ctx);
}

fn frame(ctx: &egui::Context, store: &mut LayoutStore) {
    // Host-owned: flip ui_visible from your own binding (any key / menu).
    // The kit does not register hotkeys.
    if !store.layout.ui_visible {
        show_toasts(ctx);
        store.save_if_needed(false);
        return;
    }

    const ID: &str = "my_game/inspector";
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
            // your debug widgets here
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

    show_toasts(ctx); // once per frame if you use toast()
    store.save_if_needed(false);
}
```

Notes:

- `apply_theme` / `apply_theme_with` apply `DebugTheme` (`EditorTheme` is an alias).
- `LayoutStore` writes `egui_debug_kit_layout.json` next to the exe when possible, else CWD.
- Call `show_toasts(ctx)` every frame while using `toast` / `toast_success` / `toast_error`.
- See [docs/TUTORIAL.md](docs/TUTORIAL.md) for every widget with copy-paste snippets.

### Widget snippet

```rust
use egui_debug_kit::{
    color_edit, drag_f32, field_row, foldout_section, primary_button,
    toast_success, vec3_field, DragF32Options, Vec3,
};

fn debug_ui(ctx: &egui::Context, ui: &mut egui::Ui, pos: &mut Vec3, color: &mut egui::Color32) {
    foldout_section(ui, "Transform", true, |ui| {
        field_row(ui, "Position", |ui| {
            vec3_field(ui, pos, 0.1);
        });
    });

    field_row(ui, "Albedo", |ui| {
        color_edit(ui, color);
    });

    let mut metal = 0.2_f32;
    field_row(ui, "Metallic", |ui| {
        drag_f32(ui, &mut metal, DragF32Options {
            speed: 0.01,
            min: 0.0,
            max: 1.0,
            ..Default::default()
        });
    });

    if primary_button(ui, "Reload", true).clicked() {
        toast_success(ctx, "Code reloaded");
    }
}
```

---

## Visibility

The kit exposes `DebugUiLayout::ui_visible` as a master switch (persisted in the layout JSON). It **does not register any hotkeys**. Bind a key, gamepad button, or menu in your engine and flip the flag yourself:

```rust
// Example host binding (the demo uses ` / F1 — engines should pick their own)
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

While hidden, per-window `open` / geometry are kept so panels return as they were.

---

## Widget catalog

| Widget | API |
|--------|-----|
| Primary / secondary / ghost / danger buttons | `primary_button`, `secondary_button`, `ghost_button`, `danger_button` |
| Tabs | `tabs` |
| Text / multiline | `text_field`, `multiline` |
| Search field | `search_field` |
| Combo (≤8 plain; >8 filter+scroll; width matches trigger) | `combo`, `MAX_PLAIN` (= 8) |
| Slider | `slider_f32` |
| Checkbox / radio | `checkbox_row`, `radio_row` |
| Tree | `tree_node` |
| Toolbar | `toolbar` |
| Separator | `separator` |
| Drag / scrub `f32` | `drag_f32`, `DragF32Options` |
| Per-axis Vector3 | `vec3_field`, `Vec3` |
| Size + aspect lock | `size_field` |
| Color edit | `color_edit` |
| Toggle switch | `toggle_row` |
| Status chip | `status_chip`, `StatusKind` |
| Confirm / alert / danger confirm / prompt (modal) | `confirm`, `alert`, `danger_confirm`, `prompt` |
| Toast (bottom-right, ~2.5s fade) | `toast`, `toast_success`, `toast_error`, `toast_kind`, `show_toasts`, `ToastHost`, `ToastKind` |
| Context menu | `context_menu`, `menu_item`, `menu_item_enabled`, `menu_label`, `menu_separator` |
| Tooltip | `tooltip`, `tooltip_always` |
| Progress / spinner | `progress_bar`, `progress_bar_ex`, `spinner`, `spinner_with_label` |
| Stepper ± | `stepper_f32`, `stepper_i32` |
| Hotkey hint bar | `hotkey_bar` |
| Field row (label \| content) | `field_row` |
| Foldout section | `foldout_section` |
| Muted / accent labels | `label_muted`, `accent_label` |

Theme & fonts: `apply_theme`, `apply_theme_with`, `default_theme`, `DebugTheme`, `EditorTheme`, `install_cjk_fonts`.

Window persistence: `LayoutStore`, `DebugUiLayout`, `WindowLayout`, `show_debug_window`, `debug_window`.

---

## Persistence

- Position / size / open / collapsed state are stored in JSON (default `<exe_dir>/egui_debug_kit_layout.json`).
- Global `ui_visible` is also persisted; flip it from your host (see Visibility).
- `LayoutStore::reset_windows` restores default geometry and bumps egui Area ids so layout re-seeds cleanly.

---

## Repository layout

| Path | Description |
|------|-------------|
| `src/theme.rs` | `DebugTheme` + `apply_theme` |
| `src/fonts.rs` | CJK font install helper |
| `src/widgets/` | Reusable widgets |
| `src/window_persist.rs` | `LayoutStore` / `show_debug_window` / hotkey helper |
| `src/bin/demo.rs` | eframe (glow) gallery |
| `examples/minimal_panel.rs` | Minimal runnable panel |
| `docs/TUTORIAL.md` | English tutorial |
| `docs/TUTORIAL_CN.md` | Chinese tutorial |
| `docs/examples/` | Reference snippets |
| `tokens.json` | Design tokens |
| `interactions.md` | Interaction notes (Chinese) |
| `LICENSE` | MIT license text |

---

## License

Licensed under the [MIT License](LICENSE).

```text
SPDX-License-Identifier: MIT
```

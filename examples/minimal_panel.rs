//! Minimal floating debug panel (eframe + glow).
//!
//! ```bash
//! cargo run --example minimal_panel --features demo
//! ```
//!
//! Engine integration does **not** need eframe — only `egui::Context`.
//! See `docs/TUTORIAL.md` / `docs/TUTORIAL_CN.md`.

use eframe::egui::{self, Pos2, Vec2};
use egui_debug_kit::{
    apply_theme, field_row, hotkey_bar, install_cjk_fonts, label_muted, primary_button,
    show_debug_window, show_toasts, toast_success, toggle_row,
    vec3_field, LayoutStore, Vec3, WindowLayout,
};

const ID: &str = "minimal/panel";

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 480.0])
            .with_title("egui_debug_kit — minimal_panel"),
        ..Default::default()
    };
    eframe::run_native(
        "egui_debug_kit — minimal_panel",
        options,
        Box::new(|cc| {
            let _ = install_cjk_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}

struct App {
    store: LayoutStore,
    position: Vec3,
    enabled: bool,
}

impl App {
    fn new() -> Self {
        let mut store = LayoutStore::load_or_default_at("egui_debug_kit_minimal_layout.json");
        store.ensure(
            ID,
            WindowLayout::new(true, Pos2::new(24.0, 48.0), Vec2::new(340.0, 280.0)),
        );
        Self {
            store,
            position: Vec3::new(1.0, 2.0, -3.0),
            enabled: true,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Theme applied once at startup (see main).

        // Host-owned visibility: flip `ui_visible` from your own input (any key / menu).
        // This example uses Backtick / F1 only as a sample binding — not a kit API.
        let toggle = ui.ctx().input(|i| {
            i.key_pressed(egui::Key::Backtick) || i.key_pressed(egui::Key::F1)
        });
        if toggle {
            self.store.layout.ui_visible = !self.store.layout.ui_visible;
            self.store.mark_dirty();
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui_debug_kit::default_theme().bg_app))
            .show(ui, |ui| {
                if self.store.layout.ui_visible {
                    label_muted(ui, "minimal_panel — sample: ` / F1 flips ui_visible (bind your own in engines)");
                } else {
                    label_muted(ui, "Hidden — press ` or F1 (sample binding)");
                }
            });

        if self.store.layout.ui_visible {
            let (mut open, pos, size, mut collapsed, needs_seed) = {
                let w = self.store.layout.windows.get(ID).unwrap();
                (
                    w.open,
                    w.pos2(),
                    w.size2(),
                    w.collapsed,
                    self.store.needs_seed(ID),
                )
            };
            self.store.seed_into_egui(ui.ctx(), ID);

            show_debug_window(
                ui.ctx(),
                "Minimal Inspector",
                self.store.window_id(ID),
                &mut open,
                &mut collapsed,
                pos,
                size,
                needs_seed,
                |ui| {
                    toggle_row(ui, "Enabled", &mut self.enabled);
                    field_row(ui, "Position", |ui| {
                        vec3_field(ui, &mut self.position, 0.1);
                    });
                    if primary_button(ui, "Reload", true).clicked() {
                        toast_success(ui.ctx(), "Code reloaded");
                    }
                    ui.add_space(6.0);
                    hotkey_bar(ui, &[("`", "Toggle UI (sample)"), ("F1", "Toggle UI (sample)")]);
                },
            );

            if needs_seed {
                self.store.clear_seed(ID);
            }
            let mut dirty = false;
            if let Some(w) = self.store.layout.windows.get_mut(ID) {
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
                self.store.mark_dirty();
            }
            self.store.harvest(ui.ctx(), ID);
        }

        show_toasts(ui.ctx());
        self.store.save_if_needed(false);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.store.save_now();
    }
}

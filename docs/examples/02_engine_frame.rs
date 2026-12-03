//! Minimal per-frame sketch (egui Context only — no eframe).

use egui::{Pos2, Vec2};
use egui_debug_kit::{
    apply_theme, show_debug_window, show_toasts, LayoutStore, WindowLayout,
};

const ID: &str = "my_game/inspector";

pub struct DebugUi {
    pub store: LayoutStore,
}

impl DebugUi {
    pub fn new() -> Self {
        let mut store = LayoutStore::load_or_default();
        store.ensure(
            ID,
            WindowLayout::new(true, Pos2::new(16.0, 36.0), Vec2::new(320.0, 480.0)),
        );
        Self { store }
    }

    pub fn frame(&mut self, ctx: &egui::Context) {
        apply_theme(ctx);
        // Bind visibility in the engine — any key, gamepad, or menu.
        // Example (optional): flip on Backtick / F1.
        let toggle = ctx.input(|i| {
            i.key_pressed(egui::Key::Backtick) || i.key_pressed(egui::Key::F1)
        });
        if toggle {
            self.store.layout.ui_visible = !self.store.layout.ui_visible;
            self.store.mark_dirty();
        }
        if self.store.layout.ui_visible {
            let (mut open, pos, size, mut collapsed, needs_seed) = {
                let w = self.store.layout.windows.get(ID).unwrap();
                (w.open, w.pos2(), w.size2(), w.collapsed, self.store.needs_seed(ID))
            };
            self.store.seed_into_egui(ctx, ID);
            show_debug_window(
                ctx,
                "Inspector",
                self.store.window_id(ID),
                &mut open,
                &mut collapsed,
                pos,
                size,
                needs_seed,
                |ui| {
                    ui.label("widgets go here");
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
            self.store.harvest(ctx, ID);
        }
        show_toasts(ctx);
        self.store.save_if_needed(false);
    }
}

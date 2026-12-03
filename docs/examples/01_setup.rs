//! Setup: path dep + theme + optional CJK fonts.
//!
//! Cargo.toml (engine):
//! ```toml
//! egui = "0.36"
//! egui_debug_kit = { path = "../egui-debug-kit", default-features = false }
//! ```

use egui_debug_kit::{apply_theme, install_cjk_fonts};

pub fn setup(ctx: &egui::Context) {
    let _ = install_cjk_fonts(ctx);
    apply_theme(ctx);
}

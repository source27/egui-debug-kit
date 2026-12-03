//! Horizontal separator using theme border color.

use egui::{Sense, Ui, Vec2};

/// Full-width 1px separator.
pub fn separator(ui: &mut Ui) {
    let t = crate::default_theme();
    ui.add_space(t.space_sm);
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, t.border_subtle);
    ui.add_space(t.space_sm);
}

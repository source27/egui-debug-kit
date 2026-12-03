//! Bottom-style hotkey hint strip.

use egui::{
    Align2, FontId, Frame, Label, Margin, RichText, Sense, Stroke, StrokeKind, Ui, Vec2,
};

/// Draw a bottom-strip hotkey hint bar.
///
/// Each item is `(key, action)`, e.g. `[("Ctrl+S", "保存"), ("F1", "显隐")]`.
pub fn hotkey_bar(ui: &mut Ui, items: &[(&str, &str)]) {
    let t = crate::default_theme();
    Frame::new()
        .fill(t.bg_toolbar)
        .stroke(Stroke::new(1.0, t.border_subtle))
        .inner_margin(Margin::symmetric(t.space_md as i8, t.space_sm as i8))
        .corner_radius(0.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(t.space_lg, t.space_sm);
                for (i, (key, action)) in items.iter().enumerate() {
                    if i > 0 {
                        // subtle separator between groups
                        let (sep, _) =
                            ui.allocate_exact_size(Vec2::new(1.0, t.control_height * 0.7), Sense::hover());
                        ui.painter().rect_filled(sep, 0.0, t.border_subtle);
                        ui.add_space(t.space_sm);
                    }
                    hotkey_chip(ui, key);
                    ui.add(
                        Label::new(RichText::new(*action).color(t.text_muted).size(t.font_size_sm))
                            .selectable(false),
                    );
                }
            });
        });
}

fn hotkey_chip(ui: &mut Ui, key: &str) {
    let t = crate::default_theme();
    let galley = ui.painter().layout_no_wrap(
        key.to_owned(),
        FontId::monospace(t.font_size_sm),
        t.text_bright,
    );
    let pad = Vec2::new(6.0, 2.0);
    let size = galley.size() + pad * 2.0;
    let size = size.max(Vec2::new(size.x, t.control_height * 0.85));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 0.0, t.bg_input);
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, t.border),
        StrokeKind::Inside,
    );
    let pos = Align2::CENTER_CENTER.anchor_size(rect.center(), galley.size());
    ui.painter().galley(pos.min, galley, t.text_bright);
}

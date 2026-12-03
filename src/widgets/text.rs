//! Single-line and multiline text fields with enabled/disabled (dimmed).
//!
//! Hover/focus only recolors the 1px Inside stroke — never changes allocated size.

use egui::{Frame, Margin, Response, Sense, TextEdit, TextStyle, Ui, Vec2};

use super::chrome::{paint_control_frame, paint_control_stroke};

const STROKE: f32 = 1.0;

/// Single-line text field. Disabled = dimmed + non-interactive.
pub fn text_field(ui: &mut Ui, text: &mut String, enabled: bool) -> Response {
    let t = crate::default_theme();
    let width = ui.available_width().max(40.0);
    let height = ui.spacing().interact_size.y.max(t.control_height);
    let (outer, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    // Fill first (under text); stroke after so focus color is correct.
    paint_control_frame(ui, outer, enabled, false);

    let inner = outer.shrink(STROKE);
    let response = ui
        .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_min_size(inner.size());
            let edit = TextEdit::singleline(text)
                .desired_width(inner.width())
                .margin(Margin::symmetric(4, 0))
                .frame(Frame::NONE)
                .text_color(if enabled { t.text } else { t.text_dim });
            ui.add_enabled(enabled, edit)
        })
        .inner;

    let emphasize = enabled && (response.hovered() || response.has_focus());
    paint_control_stroke(ui, outer, enabled, emphasize);
    response
}

/// Multiline text area. `min_rows` sets the minimum visible height.
pub fn multiline(ui: &mut Ui, text: &mut String, min_rows: usize, enabled: bool) -> Response {
    let t = crate::default_theme();
    let width = ui.available_width().max(40.0);
    let rows = min_rows.max(1);
    let row_h = ui.text_style_height(&TextStyle::Body);
    let height = row_h * rows as f32 + 8.0;
    let (outer, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    paint_control_frame(ui, outer, enabled, false);

    let inner = outer.shrink(STROKE);
    let response = ui
        .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_min_size(inner.size());
            let edit = TextEdit::multiline(text)
                .desired_width(inner.width())
                .desired_rows(rows)
                .margin(Margin::symmetric(4, 2))
                .frame(Frame::NONE)
                .text_color(if enabled { t.text } else { t.text_dim });
            ui.add_enabled(enabled, edit)
        })
        .inner;

    let emphasize = enabled && (response.hovered() || response.has_focus());
    paint_control_stroke(ui, outer, enabled, emphasize);
    response
}

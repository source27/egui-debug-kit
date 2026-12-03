//! Checkbox and radio rows with enabled/disabled.

use egui::{Response, Sense, Stroke, StrokeKind, Ui, Vec2};

/// Checkbox + label row.
pub fn checkbox_row(ui: &mut Ui, label: &str, value: &mut bool, enabled: bool) -> Response {
    let t = crate::default_theme();
    ui.horizontal(|ui| {
        let size = Vec2::splat(t.control_height.min(16.0));
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut resp) = ui.allocate_exact_size(size, sense);

        let border = if !enabled {
            t.border_subtle
        } else if resp.hovered() {
            t.border_focus
        } else {
            t.border
        };
        let fill = if *value {
            if enabled {
                t.accent
            } else {
                t.text_dim
            }
        } else {
            t.bg_input
        };
        ui.painter().rect_filled(rect, 0.0, fill);
        ui.painter()
            .rect_stroke(rect, 0.0, Stroke::new(1.0, border), StrokeKind::Inside);

        if *value {
            // Simple check mark as two line segments
            let c = if enabled { t.text_bright } else { t.text_dim };
            let a = egui::pos2(rect.min.x + 3.0, rect.center().y);
            let b = egui::pos2(rect.center().x - 1.0, rect.max.y - 3.0);
            let d = egui::pos2(rect.max.x - 3.0, rect.min.y + 3.0);
            ui.painter().line_segment([a, b], Stroke::new(1.5, c));
            ui.painter().line_segment([b, d], Stroke::new(1.5, c));
        }

        if enabled && resp.clicked() {
            *value = !*value;
            resp.mark_changed();
        }

        let label_color = if enabled { t.text } else { t.text_dim };
        ui.label(egui::RichText::new(label).color(label_color));
        resp
    })
    .inner
}

/// Radio button + label. Caller manages the selected index / exclusive group.
pub fn radio_row(ui: &mut Ui, label: &str, selected: bool, enabled: bool) -> Response {
    let t = crate::default_theme();
    ui.horizontal(|ui| {
        let size = Vec2::splat(t.control_height.min(16.0));
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(size, sense);

        let border = if !enabled {
            t.border_subtle
        } else if resp.hovered() {
            t.border_focus
        } else {
            t.border
        };
        ui.painter().circle_stroke(rect.center(), size.x * 0.45, Stroke::new(1.0, border));
        if selected {
            let fill = if enabled { t.accent } else { t.text_dim };
            ui.painter()
                .circle_filled(rect.center(), size.x * 0.22, fill);
        }

        let label_color = if enabled { t.text } else { t.text_dim };
        ui.label(egui::RichText::new(label).color(label_color));
        resp
    })
    .inner
}

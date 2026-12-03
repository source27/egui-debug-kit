//! Tweeq-like switch with clear on/off track.

use egui::{Color32, CursorIcon, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

/// Animated-looking switch (instant thumb position) + label.
pub fn toggle_row(ui: &mut Ui, label: &str, value: &mut bool) -> Response {
    let t = crate::default_theme();
    ui.horizontal(|ui| {
        let track_w = 32.0;
        let track_h = 16.0;
        let (rect, mut resp) =
            ui.allocate_exact_size(Vec2::new(track_w, track_h), Sense::click());
        if resp.clicked() {
            *value = !*value;
            resp.mark_changed();
        }

        let fill = if *value { t.accent } else { t.bg_input };
        let border = if resp.hovered() {
            t.border_focus
        } else if *value {
            t.accent_hover
        } else {
            t.border
        };
        ui.painter().rect_filled(rect, 0.0, fill);
        ui.painter()
            .rect_stroke(rect, 0.0, Stroke::new(1.0, border), StrokeKind::Inside);

        let thumb_w = 12.0;
        let pad = 2.0;
        let thumb_x = if *value {
            rect.max.x - pad - thumb_w
        } else {
            rect.min.x + pad
        };
        let thumb = egui::Rect::from_min_size(
            egui::pos2(thumb_x, rect.min.y + pad),
            Vec2::new(thumb_w, track_h - pad * 2.0),
        );
        ui.painter().rect_filled(
            thumb,
            0.0,
            if *value {
                t.text_bright
            } else {
                t.text_muted
            },
        );

        // Pressed inset overlay
        if resp.is_pointer_button_down_on() {
            ui.painter().rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(0, 0, 0, 40),
            );
        }

        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        ui.label(egui::RichText::new(label).color(t.text));
        resp
    })
    .inner
}

//! Tweeq InputSize — W/H with optional aspect lock.

use egui::{FontId, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use super::drag::{drag_f32, DragF32Options};

/// Width / height fields with a chain lock toggle (aspect ratio).
pub fn size_field(
    ui: &mut Ui,
    width: &mut f32,
    height: &mut f32,
    locked: &mut bool,
) -> Response {
    let t = crate::default_theme();
    let opts = DragF32Options {
        speed: 1.0,
        min: 0.0,
        max: 1.0e7,
        decimals: Some(1),
        show_bar: false,
        width: Some(56.0),
        ..Default::default()
    };

    let mut ratio = if *width > 0.0 { *height / *width } else { 1.0 };
    let mut response: Option<Response> = None;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.label(egui::RichText::new("W").color(t.text_muted).monospace());
        let rw = drag_f32(ui, width, opts);
        if rw.changed() && *locked && *width > 0.0 {
            *height = *width * ratio;
        }
        response = Some(rw);

        // Chain lock button
        let (lock_rect, lock_resp) =
            ui.allocate_exact_size(Vec2::new(18.0, ui.spacing().interact_size.y), Sense::click());
        let fill = if *locked { t.accent } else { t.bg_panel_raised };
        ui.painter().rect_filled(lock_rect, 0.0, fill);
        ui.painter().rect_stroke(
            lock_rect,
            0.0,
            Stroke::new(1.0, if lock_resp.hovered() { t.border_focus } else { t.border }),
            StrokeKind::Inside,
        );
        ui.painter().text(
            lock_rect.center(),
            egui::Align2::CENTER_CENTER,
            if *locked { "⛓" } else { "═" },
            FontId::proportional(11.0),
            t.text_bright,
        );
        if lock_resp.clicked() {
            *locked = !*locked;
            if *locked && *width > 0.0 {
                ratio = *height / *width;
            }
        }
        if let Some(r) = response.take() {
            response = Some(r.union(lock_resp));
        }

        ui.label(egui::RichText::new("H").color(t.text_muted).monospace());
        let rh = drag_f32(ui, height, opts);
        if rh.changed() && *locked && ratio > 0.0 {
            *width = *height / ratio;
        }
        if let Some(r) = response.take() {
            response = Some(r.union(rh));
        }
    });

    response.expect("size_field")
}

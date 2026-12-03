use egui::{Color32, FontId, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use super::drag::{drag_f32, DragF32Options};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Default for Vec3 {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

fn axis_badge(ui: &mut Ui, letter: &str, bg: Color32) {
    let h = ui.spacing().interact_size.y;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(16.0, h), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, bg);
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, bg.gamma_multiply(1.2)),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        FontId::proportional(10.0),
        Color32::from_rgb(0x12, 0x12, 0x14),
    );
}

/// XYZ scrub fields with vivid axis badges (Tweeq InputVec feel).
pub fn vec3_field(ui: &mut Ui, value: &mut Vec3, speed: f64) -> Response {
    let theme = crate::default_theme();
    let opts = DragF32Options {
        speed,
        decimals: Some(3),
        show_bar: false,
        width: Some(64.0),
        ..DragF32Options::default()
    };

    let mut response: Option<Response> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        axis_badge(ui, "X", theme.axis_x);
        let rx = drag_f32(ui, &mut value.x, opts);
        response = Some(rx);
        axis_badge(ui, "Y", theme.axis_y);
        let ry = drag_f32(ui, &mut value.y, opts);
        if let Some(r) = response.take() {
            response = Some(r.union(ry));
        }
        axis_badge(ui, "Z", theme.axis_z);
        let rz = drag_f32(ui, &mut value.z, opts);
        if let Some(r) = response.take() {
            response = Some(r.union(rz));
        }
    });
    response.expect("vec3_field")
}

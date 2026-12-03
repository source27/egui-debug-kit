use egui::{Color32, FontId, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Ready,
    Warn,
    Error,
}

impl StatusKind {
    fn label(self) -> &'static str {
        match self {
            StatusKind::Ready => "Ready",
            StatusKind::Warn => "Warn",
            StatusKind::Error => "Error",
        }
    }

    fn colors(self) -> (Color32, Color32) {
        let t = crate::default_theme();
        match self {
            StatusKind::Ready => (
                Color32::from_rgba_unmultiplied(0x3d, 0xd6, 0xb0, 55),
                t.success,
            ),
            StatusKind::Warn => (
                Color32::from_rgba_unmultiplied(0xe0, 0xb8, 0x00, 55),
                t.warning,
            ),
            StatusKind::Error => (
                Color32::from_rgba_unmultiplied(0xd4, 0x45, 0x2a, 70),
                t.danger,
            ),
        }
    }
}

pub fn status_chip(ui: &mut Ui, kind: StatusKind) -> Response {
    let (bg, fg) = kind.colors();
    let text = kind.label();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(10.0), fg);
    let pad = Vec2::new(8.0, 3.0);
    let size = galley.size() + pad * 2.0;
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 0.0, bg);
    ui.painter()
        .rect_stroke(rect, 0.0, Stroke::new(1.0, fg), StrokeKind::Inside);
    // Left accent bar
    ui.painter().rect_filled(
        egui::Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
        0.0,
        fg,
    );
    ui.painter().galley(rect.min + pad + Vec2::new(2.0, 0.0), galley, fg);
    resp
}

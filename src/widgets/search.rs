//! Search / filter field — same fixed 1px Inside chrome as [`super::text`].

use egui::{Frame, Margin, Response, Sense, TextEdit, Ui, Vec2};

use super::chrome::{paint_control_frame, paint_control_stroke};

const STROKE: f32 = 1.0;

/// Simple search / filter field with a placeholder.
pub fn search_field(ui: &mut Ui, text: &mut String) -> Response {
    let theme = crate::default_theme();
    let width = ui.available_width().max(40.0);
    let height = ui.spacing().interact_size.y.max(theme.control_height);
    let (outer, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    paint_control_frame(ui, outer, true, false);

    let inner = outer.shrink(STROKE);
    let response = ui
        .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_min_size(inner.size());
            let edit = TextEdit::singleline(text)
                .hint_text(egui::RichText::new("Search…").color(theme.text_dim))
                .desired_width(inner.width())
                .margin(Margin::symmetric(4, 0))
                .frame(Frame::NONE)
                .text_color(theme.text);
            ui.add(edit)
        })
        .inner;

    let emphasize = response.hovered() || response.has_focus();
    paint_control_stroke(ui, outer, true, emphasize);
    response
}

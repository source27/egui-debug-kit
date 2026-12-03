//! Themed hover tooltips.

use egui::{Label, Response, RichText, Ui};

/// Show short hover text on `response`, using kit colors / non-selectable label.
///
/// Returns the same [`Response`] for chaining.
pub fn tooltip(response: Response, text: impl AsRef<str>) -> Response {
    let text = text.as_ref().to_owned();
    response.on_hover_ui(|ui| {
        paint_tooltip_body(ui, &text);
    })
}

/// Always show the tooltip (even when not hovering) — useful for demos / focus help.
pub fn tooltip_always(response: &Response, text: impl AsRef<str>) {
    let text = text.as_ref().to_owned();
    response.show_tooltip_ui(|ui| {
        paint_tooltip_body(ui, &text);
    });
}

fn paint_tooltip_body(ui: &mut Ui, text: &str) {
    let t = crate::default_theme();
    ui.set_max_width(ui.spacing().tooltip_width);
    ui.add(
        Label::new(RichText::new(text).color(t.text).size(t.font_size_sm)).selectable(false),
    );
}

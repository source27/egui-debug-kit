use egui::{Response, RichText, Ui};

/// Muted secondary label (property names, hints).
pub fn label_muted(ui: &mut Ui, text: impl Into<String>) -> Response {
    let color = crate::default_theme().text_muted;
    ui.label(RichText::new(text.into()).color(color))
}

/// Accent label (type names, success-ish highlights). Uses teal accent text.
pub fn accent_label(ui: &mut Ui, text: impl Into<String>) -> Response {
    let color = crate::default_theme().text_accent;
    ui.label(RichText::new(text.into()).color(color))
}

use egui::{CollapsingHeader, Ui};

/// Collapsing section with Inspector styling.
///
/// `default_open` controls the initial open state (remembered by egui Id).
/// Returns whether the body was shown this frame.
pub fn foldout_section(
    ui: &mut Ui,
    title: &str,
    default_open: bool,
    add_body: impl FnOnce(&mut Ui),
) -> bool {
    let theme = crate::default_theme();
    let header = CollapsingHeader::new(egui::RichText::new(title).color(theme.text_bright))
        .default_open(default_open)
        .show_background(false);

    let resp = header.show(ui, add_body);
    resp.body_returned.is_some()
}

//! Collapsible tree node.

use egui::{Id, Response, Sense, Ui, Vec2};

/// Tree / hierarchy node with open state owned by the caller.
///
/// When `*open`, `add_contents` is shown indented under the header.
pub fn tree_node(
    ui: &mut Ui,
    id: impl Into<Id>,
    label: &str,
    open: &mut bool,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    let t = crate::default_theme();
    let id = id.into();
    let header = ui.horizontal(|ui| {
        ui.push_id(id, |ui| {
            let arrow = if *open { "▼" } else { "▶" };
            let (rect, resp) = ui.allocate_exact_size(
                Vec2::new(14.0, ui.spacing().interact_size.y),
                Sense::click(),
            );
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                arrow,
                egui::FontId::proportional(t.font_size_sm),
                t.text_muted,
            );
            if resp.clicked() {
                *open = !*open;
            }
            ui.label(egui::RichText::new(label).color(t.text));
            resp
        })
        .inner
    });

    let resp = header.inner;
    if *open {
        ui.indent(id.with("body"), |ui| {
            add_contents(ui);
        });
    }
    resp
}

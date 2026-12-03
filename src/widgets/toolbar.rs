//! Horizontal toolbar strip helper.

use egui::Ui;

/// Draw a raised horizontal toolbar strip; contents added via closure.
pub fn toolbar(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    let t = crate::default_theme();
    egui::Frame::NONE
        .fill(t.bg_toolbar)
        .stroke(egui::Stroke::new(1.0, t.border_subtle))
        .inner_margin(egui::Margin::symmetric(t.space_md as i8, t.space_sm as i8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_width(ui.available_width());
                add_contents(ui);
            });
        });
}

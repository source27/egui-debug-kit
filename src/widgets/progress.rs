//! Square progress bar + accent spinner.

use egui::{
    Align2, FontId, Response, Sense, Spinner, Stroke, StrokeKind, Ui, Vec2,
};

/// Progress bar for `t` in `0..=1`. Square chrome, accent fill, percentage label.
pub fn progress_bar(ui: &mut Ui, t: f32) -> Response {
    progress_bar_ex(ui, t, true)
}

/// Like [`progress_bar`], with optional percentage text.
pub fn progress_bar_ex(ui: &mut Ui, t: f32, show_pct: bool) -> Response {
    let theme = crate::default_theme();
    let progress = t.clamp(0.0, 1.0);
    let height = ui.spacing().interact_size.y.max(theme.control_height);
    let width = ui.available_width().max(64.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, 0.0, theme.bg_input);
        let fill_w = (rect.width() * progress).max(if progress > 0.0 { 2.0 } else { 0.0 });
        if fill_w > 0.0 {
            let fill_rect =
                egui::Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height()));
            ui.painter().rect_filled(fill_rect, 0.0, theme.accent);
        }
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, theme.border),
            StrokeKind::Inside,
        );

        if show_pct {
            let label = format!("{}%", (progress * 100.0).round() as i32);
            let galley = ui.painter().layout_no_wrap(
                label,
                FontId::proportional(theme.font_size_sm),
                theme.text_bright,
            );
            let pos = Align2::CENTER_CENTER.anchor_size(rect.center(), galley.size());
            ui.painter().galley(pos.min, galley, theme.text_bright);
        }
    }
    resp
}

/// Indeterminate loading spinner (accent color, control-height size).
pub fn spinner(ui: &mut Ui) -> Response {
    let theme = crate::default_theme();
    let size = ui.spacing().interact_size.y.max(theme.control_height);
    ui.add(Spinner::new().size(size).color(theme.accent_cyan))
}

/// Spinner with an optional muted status label to the right.
pub fn spinner_with_label(ui: &mut Ui, label: &str) -> Response {
    let theme = crate::default_theme();
    ui.horizontal(|ui| {
        let resp = spinner(ui);
        ui.add_space(theme.space_md);
        ui.label(egui::RichText::new(label).color(theme.text_muted));
        resp
    })
    .inner
}

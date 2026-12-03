//! Buttons with explicit idle / hover / pressed paints (square corners).

use egui::{Color32, CursorIcon, Pos2, Rect, Response, Sense, Stroke, TextStyle, Ui, Vec2};

fn paint_button(
    ui: &mut Ui,
    text: &str,
    idle: Color32,
    hover: Color32,
    pressed: Color32,
    fg: Color32,
    border_idle: Color32,
    enabled: bool,
) -> Response {
    let t = crate::default_theme();
    let pad = ui.spacing().button_padding;
    let text_color = if enabled { fg } else { t.text_dim };
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Button.resolve(ui.style()),
        text_color,
    );
    let size = galley.size() + pad * 2.0;
    let size = size.max(Vec2::new(size.x, ui.spacing().interact_size.y));
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);

    let (fill, border) = if !enabled {
        (
            Color32::from_rgba_unmultiplied(idle.r(), idle.g(), idle.b(), 90),
            t.border_subtle,
        )
    } else if resp.is_pointer_button_down_on() {
        (pressed, t.border_focus)
    } else if resp.hovered() {
        (hover, t.border_focus)
    } else {
        (idle, border_idle)
    };

    // Pressed: draw inset by 1px for tactile feedback
    let draw_rect = if enabled && resp.is_pointer_button_down_on() {
        Rect::from_min_max(rect.min + Vec2::splat(1.0), rect.max - Vec2::splat(0.0))
    } else {
        rect
    };

    ui.painter().rect_filled(draw_rect, 0.0, fill);
    ui.painter()
        .rect_stroke(rect, 0.0, Stroke::new(1.0, border), egui::StrokeKind::Inside);

    let text_pos = if enabled && resp.is_pointer_button_down_on() {
        Pos2::new(rect.center().x + 0.5, rect.center().y + 0.5)
    } else {
        rect.center()
    };
    ui.painter().galley(
        text_pos - galley.size() * 0.5,
        galley,
        text_color,
    );

    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn primary_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let t = crate::default_theme();
    paint_button(
        ui,
        text,
        t.accent,
        t.accent_hover,
        t.accent_pressed,
        t.text_bright,
        t.accent,
        enabled,
    )
}

pub fn secondary_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let t = crate::default_theme();
    paint_button(
        ui,
        text,
        t.bg_panel_raised,
        t.bg_hover,
        t.bg_pressed,
        t.text,
        t.border,
        enabled,
    )
}

pub fn ghost_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let t = crate::default_theme();
    paint_button(
        ui,
        text,
        Color32::TRANSPARENT,
        t.bg_hover,
        t.bg_pressed,
        t.text,
        t.border,
        enabled,
    )
}

pub fn danger_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let t = crate::default_theme();
    paint_button(
        ui,
        text,
        t.danger,
        t.danger_hover,
        t.danger_pressed,
        t.text_bright,
        t.danger,
        enabled,
    )
}

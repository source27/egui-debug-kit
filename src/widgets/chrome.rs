//! Shared control chrome: always 1px Inside stroke so hover/focus never grows layout.

use egui::{Color32, Rect, Stroke, StrokeKind, Ui};

use crate::DebugTheme;

/// Border color for a control frame. Width is always 1px — only color changes.
#[inline]
pub fn control_border(t: &DebugTheme, enabled: bool, emphasize: bool) -> Color32 {
    if !enabled {
        t.border_subtle
    } else if emphasize {
        t.border_focus
    } else {
        t.border
    }
}

/// Fill + 1px Inside stroke. Call fill before child content; stroke after is fine too
/// (Inside stroke stays within `rect`).
pub fn paint_control_frame(ui: &Ui, rect: Rect, enabled: bool, emphasize: bool) {
    let t = crate::default_theme();
    let fill = if enabled {
        t.bg_input
    } else {
        Color32::from_rgba_unmultiplied(t.bg_input.r(), t.bg_input.g(), t.bg_input.b(), 120)
    };
    ui.painter().rect_filled(rect, 0.0, fill);
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, control_border(&t, enabled, emphasize)),
        StrokeKind::Inside,
    );
}

/// Stroke-only (when fill was already painted). Always 1px Inside.
pub fn paint_control_stroke(ui: &Ui, rect: Rect, enabled: bool, emphasize: bool) {
    let t = crate::default_theme();
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, control_border(&t, enabled, emphasize)),
        StrokeKind::Inside,
    );
}

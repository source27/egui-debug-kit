//! Tweeq-inspired numeric scrub: drag bar + Shift fine / Alt coarse.
//!
//! Layout size is fixed: hover/focus only recolors the 1px Inside stroke.
//! Inner [`DragValue`] chrome is disabled so egui Button/TextEdit stroke
//! cannot expand the field (the bug that made Inspector Transform XYZ jump).

use egui::{
    CursorIcon, Direction, DragValue, FontId, Layout, Response, Sense, Stroke, TextStyle, Ui,
    UiBuilder, Vec2,
};

use super::chrome::{paint_control_frame, paint_control_stroke};

const STROKE: f32 = 1.0;

/// Options for [`drag_f32`].
#[derive(Debug, Clone, Copy)]
pub struct DragF32Options {
    /// Base drag speed. Default `0.1`.
    pub speed: f64,
    pub min: f32,
    pub max: f32,
    pub suffix: Option<&'static str>,
    pub prefix: Option<&'static str>,
    pub decimals: Option<usize>,
    /// Draw Tweeq-style fill bar when min/max are finite. Default true.
    pub show_bar: bool,
    /// Desired width; `None` = expand a bit.
    pub width: Option<f32>,
}

impl Default for DragF32Options {
    fn default() -> Self {
        Self {
            speed: 0.1,
            min: f32::NEG_INFINITY,
            max: f32::INFINITY,
            suffix: None,
            prefix: None,
            decimals: None,
            show_bar: true,
            width: None,
        }
    }
}

/// Drag-to-scrub `f32` with optional progress bar (Tweeq InputNumber `bar`).
///
/// - Drag horizontally to change value (cursor: resize-horizontal)
/// - **Shift** = fine (÷10, egui built-in when Shift-only)
/// - **Alt** = coarse (×10 speed)
/// - Click to type; monospace digits
///
/// Hover/focus never changes allocated size: border is always 1px
/// [`egui::StrokeKind::Inside`] (via [`paint_control_stroke`]).
pub fn drag_f32(ui: &mut Ui, value: &mut f32, opts: DragF32Options) -> Response {
    let t = crate::default_theme();
    let alt = ui.input(|i| i.modifiers.alt);
    let speed = if alt { opts.speed * 10.0 } else { opts.speed };

    let height = ui.spacing().interact_size.y.max(t.control_height);
    let width = opts
        .width
        .unwrap_or_else(|| ui.available_width().clamp(72.0, 160.0));
    let desired = Vec2::new(width, height);

    // Fixed outer slot — parent layout never sees hover size changes.
    let (outer, sens) = ui.allocate_exact_size(desired, Sense::hover());

    // Fill under content; final stroke painted after so hover color is correct.
    paint_control_frame(ui, outer, true, false);

    if opts.show_bar && opts.min.is_finite() && opts.max.is_finite() && opts.max > opts.min {
        let t01 = ((*value - opts.min) / (opts.max - opts.min)).clamp(0.0, 1.0);
        let bar = egui::Rect::from_min_size(outer.min, Vec2::new(outer.width() * t01, outer.height()));
        ui.painter().rect_filled(bar, 0.0, t.bg_scrub_bar);
    }

    let inner = outer.shrink(STROKE);
    // `new_child` (not `scope_builder`): space already taken by `allocate_exact_size`.
    // `scope_builder` would `advance_cursor_after_rect(child.min_rect())` and let a
    // taller DragValue/Button on hover reflow the Inspector row height.
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::centered_and_justified(Direction::LeftToRight)),
    );
    child.set_min_size(inner.size());
    // DragValue uses Button (idle) / TextEdit (focus). Kill their chrome so only
    // our Inside stroke is visible, and keep min height ≤ inner (no overflow).
    child.visuals_mut().button_frame = false;
    child.visuals_mut().extreme_bg_color = egui::Color32::TRANSPARENT;
    child.visuals_mut().text_edit_bg_color = Some(egui::Color32::TRANSPARENT);
    child.visuals_mut().widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
    child.visuals_mut().widgets.hovered.bg_fill = egui::Color32::TRANSPARENT;
    child.visuals_mut().widgets.active.bg_fill = egui::Color32::TRANSPARENT;
    child.visuals_mut().widgets.open.bg_fill = egui::Color32::TRANSPARENT;
    child.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.active.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.open.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.inactive.expansion = 0.0;
    child.visuals_mut().widgets.hovered.expansion = 0.0;
    child.visuals_mut().widgets.active.expansion = 0.0;
    child.visuals_mut().widgets.open.expansion = 0.0;
    // Selection stroke on TextEdit focus — keep color, width must stay 1 (reserved).
    child.visuals_mut().selection.stroke = Stroke::new(1.0, t.border_focus);
    child.spacing_mut().interact_size.y = inner.height();
    child.spacing_mut().button_padding = egui::vec2(4.0, 0.0);
    child.style_mut().override_font_id = Some(FontId::monospace(t.font_size_sm));
    let _ = TextStyle::Monospace;

    let mut dv = DragValue::new(value)
        .speed(speed)
        .range(opts.min..=opts.max);
    if let Some(prefix) = opts.prefix {
        dv = dv.prefix(prefix);
    }
    if let Some(suffix) = opts.suffix {
        dv = dv.suffix(suffix);
    }
    if let Some(decimals) = opts.decimals {
        dv = dv.max_decimals(decimals).min_decimals(decimals);
    } else {
        dv = dv.max_decimals(4);
    }
    let response = child.add(dv);

    let emphasize = response.hovered() || response.has_focus() || sens.hovered();
    paint_control_stroke(ui, outer, true, emphasize);

    // Left accent strip (paint-only, inside outer rect).
    if emphasize {
        let strip = egui::Rect::from_min_size(outer.min, Vec2::new(2.0, outer.height()));
        ui.painter().rect_filled(strip, 0.0, t.accent);
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }

    let response = response.union(sens);
    if response.dragged() || response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    response
}

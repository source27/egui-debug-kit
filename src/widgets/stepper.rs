//! Numeric stepper: − / editable value / +.

use egui::{
    CursorIcon, Direction, DragValue, Layout, Response, Sense, Stroke, StrokeKind, TextStyle, Ui,
    UiBuilder, Vec2,
};

use super::chrome::{paint_control_frame, paint_control_stroke};

const STROKE: f32 = 1.0;

/// `f32` stepper: minus button, editable value, plus button.
///
/// `step` is the delta per click; value is clamped to `range`.
/// Disabled = dimmed chrome + non-interactive.
pub fn stepper_f32(
    ui: &mut Ui,
    value: &mut f32,
    step: f32,
    range: std::ops::RangeInclusive<f32>,
    enabled: bool,
) -> Response {
    let (lo, hi) = (*range.start(), *range.end());
    let mut changed = false;
    let resp = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if step_button(ui, "−", enabled && *value > lo).clicked() {
                *value = (*value - step).clamp(lo, hi);
                changed = true;
            }
            let edit = value_edit_f32(ui, value, lo, hi, enabled);
            if edit.changed() {
                changed = true;
            }
            if step_button(ui, "+", enabled && *value < hi).clicked() {
                *value = (*value + step).clamp(lo, hi);
                changed = true;
            }
            edit
        })
        .inner;
    let mut out = resp;
    if changed {
        out.mark_changed();
    }
    out
}

/// `i32` stepper: minus button, editable value, plus button.
pub fn stepper_i32(
    ui: &mut Ui,
    value: &mut i32,
    step: i32,
    range: std::ops::RangeInclusive<i32>,
    enabled: bool,
) -> Response {
    let (lo, hi) = (*range.start(), *range.end());
    let mut changed = false;
    let resp = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if step_button(ui, "−", enabled && *value > lo).clicked() {
                *value = (*value - step).clamp(lo, hi);
                changed = true;
            }
            let edit = value_edit_i32(ui, value, lo, hi, enabled);
            if edit.changed() {
                changed = true;
            }
            if step_button(ui, "+", enabled && *value < hi).clicked() {
                *value = (*value + step).clamp(lo, hi);
                changed = true;
            }
            edit
        })
        .inner;
    let mut out = resp;
    if changed {
        out.mark_changed();
    }
    out
}

fn step_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let t = crate::default_theme();
    let h = ui.spacing().interact_size.y.max(t.control_height);
    let size = Vec2::new(h, h);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);

    let (fill, border, fg) = if !enabled {
        (
            egui::Color32::from_rgba_unmultiplied(
                t.bg_panel_raised.r(),
                t.bg_panel_raised.g(),
                t.bg_panel_raised.b(),
                90,
            ),
            t.border_subtle,
            t.text_dim,
        )
    } else if resp.is_pointer_button_down_on() {
        (t.bg_pressed, t.border_focus, t.text_bright)
    } else if resp.hovered() {
        (t.bg_hover, t.border_focus, t.text_bright)
    } else {
        (t.bg_panel_raised, t.border, t.text)
    };

    ui.painter().rect_filled(rect, 0.0, fill);
    ui.painter()
        .rect_stroke(rect, 0.0, Stroke::new(1.0, border), StrokeKind::Inside);

    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), TextStyle::Button.resolve(ui.style()), fg);
    ui.painter()
        .galley(rect.center() - galley.size() * 0.5, galley, fg);

    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn value_edit_f32(ui: &mut Ui, value: &mut f32, lo: f32, hi: f32, enabled: bool) -> Response {
    let t = crate::default_theme();
    let h = ui.spacing().interact_size.y.max(t.control_height);
    let w = 64.0_f32.max(ui.available_width().min(96.0));
    let (outer, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    paint_control_frame(ui, outer, enabled, false);

    let inner = outer.shrink(STROKE);
    // new_child: do not let DragValue hover stroke reflow row height.
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::centered_and_justified(Direction::LeftToRight)),
    );
    child.set_min_size(inner.size());
    child.visuals_mut().button_frame = false;
    child.visuals_mut().extreme_bg_color = egui::Color32::TRANSPARENT;
    child.visuals_mut().text_edit_bg_color = Some(egui::Color32::TRANSPARENT);
    child.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.active.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.inactive.expansion = 0.0;
    child.visuals_mut().widgets.hovered.expansion = 0.0;
    child.visuals_mut().widgets.active.expansion = 0.0;
    child.spacing_mut().interact_size.y = inner.height();
    child.spacing_mut().button_padding = egui::vec2(4.0, 0.0);
    let speed = (((hi - lo).abs() / 100.0) as f64).max(0.01);
    let dv = DragValue::new(value)
        .range(lo..=hi)
        .speed(speed)
        .max_decimals(3);
    let response = child.add_enabled(enabled, dv);

    let emphasize = enabled && (response.hovered() || response.has_focus());
    paint_control_stroke(ui, outer, enabled, emphasize);
    response
}

fn value_edit_i32(ui: &mut Ui, value: &mut i32, lo: i32, hi: i32, enabled: bool) -> Response {
    let t = crate::default_theme();
    let h = ui.spacing().interact_size.y.max(t.control_height);
    let w = 64.0_f32.max(ui.available_width().min(96.0));
    let (outer, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    paint_control_frame(ui, outer, enabled, false);

    let inner = outer.shrink(STROKE);
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::centered_and_justified(Direction::LeftToRight)),
    );
    child.set_min_size(inner.size());
    child.visuals_mut().button_frame = false;
    child.visuals_mut().extreme_bg_color = egui::Color32::TRANSPARENT;
    child.visuals_mut().text_edit_bg_color = Some(egui::Color32::TRANSPARENT);
    child.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.active.bg_stroke = Stroke::NONE;
    child.visuals_mut().widgets.inactive.expansion = 0.0;
    child.visuals_mut().widgets.hovered.expansion = 0.0;
    child.visuals_mut().widgets.active.expansion = 0.0;
    child.spacing_mut().interact_size.y = inner.height();
    child.spacing_mut().button_padding = egui::vec2(4.0, 0.0);
    let dv = DragValue::new(value).range(lo..=hi).speed(1.0);
    let response = child.add_enabled(enabled, dv);

    let emphasize = enabled && (response.hovered() || response.has_focus());
    paint_control_stroke(ui, outer, enabled, emphasize);
    response
}

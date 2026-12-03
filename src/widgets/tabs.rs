//! Top horizontal tab strip.

use egui::{CursorIcon, Response, Sense, Stroke, TextStyle, Ui, Vec2};

/// Top tab strip. Caller draws the body for `*selected`.
///
/// Returns the strip response; selection changes when a tab is clicked.
pub fn tabs(ui: &mut Ui, labels: &[&str], selected: &mut usize) -> Response {
    let t = crate::default_theme();
    if labels.is_empty() {
        return ui.allocate_response(Vec2::ZERO, Sense::hover());
    }
    if *selected >= labels.len() {
        *selected = 0;
    }

    let pad_x = 10.0;
    let pad_y = 4.0;
    let height = ui.spacing().interact_size.y.max(t.control_height);

    let mut full_resp: Option<Response> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, label) in labels.iter().enumerate() {
            let galley = ui.painter().layout_no_wrap(
                (*label).to_owned(),
                TextStyle::Button.resolve(ui.style()),
                if i == *selected {
                    t.text_bright
                } else {
                    t.text_muted
                },
            );
            let size = Vec2::new(galley.size().x + pad_x * 2.0, height + pad_y);
            let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

            let hovered = resp.hovered();
            let is_sel = i == *selected;
            let fill = if is_sel {
                t.bg_panel_raised
            } else if hovered {
                t.bg_hover
            } else {
                t.bg_toolbar
            };
            ui.painter().rect_filled(rect, 0.0, fill);

            let fg = if is_sel {
                t.text_bright
            } else if hovered {
                t.text
            } else {
                t.text_muted
            };
            let g = ui.painter().layout_no_wrap(
                (*label).to_owned(),
                TextStyle::Button.resolve(ui.style()),
                fg,
            );
            ui.painter()
                .galley(rect.center() - g.size() * 0.5, g, fg);

            // Underline accent for selected
            if is_sel {
                let y = rect.max.y - 1.5;
                ui.painter().line_segment(
                    [egui::pos2(rect.min.x + 2.0, y), egui::pos2(rect.max.x - 2.0, y)],
                    Stroke::new(2.0, t.accent),
                );
            } else {
                ui.painter().line_segment(
                    [egui::pos2(rect.min.x, rect.max.y - 0.5), egui::pos2(rect.max.x, rect.max.y - 0.5)],
                    Stroke::new(1.0, t.border_subtle),
                );
            }

            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                *selected = i;
            }

            full_resp = Some(match full_resp.take() {
                Some(prev) => prev.union(resp),
                None => resp,
            });
        }
    });

    // Bottom rule under the whole strip
    let avail = ui.available_width();
    let (rule_rect, _) = ui.allocate_exact_size(Vec2::new(avail, 1.0), Sense::hover());
    ui.painter().rect_filled(rule_rect, 0.0, t.border_subtle);

    full_resp.unwrap_or_else(|| ui.allocate_response(Vec2::ZERO, Sense::hover()))
}

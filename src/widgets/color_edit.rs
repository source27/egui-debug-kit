//! Color swatch + hex field (hex uses fixed 1px Inside chrome).

use egui::{Color32, Frame, Margin, Response, Sense, TextEdit, Ui, Vec2};

use super::chrome::{paint_control_frame, paint_control_stroke};

const STROKE: f32 = 1.0;

/// Color picker button + editable hex (`#RRGGBB` / `#RRGGBBAA`).
pub fn color_edit(ui: &mut Ui, color: &mut Color32) -> Response {
    let t = crate::default_theme();
    let mut changed = false;

    let resp = ui.horizontal(|ui| {
        let picker = ui.color_edit_button_srgba(color);

        let [r, g, b, a] = color.to_srgba_unmultiplied();
        let mut hex = format!("#{r:02X}{g:02X}{b:02X}{a:02X}");

        let width = 88.0;
        let height = ui.spacing().interact_size.y.max(t.control_height);
        let (outer, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        paint_control_frame(ui, outer, true, false);

        let inner = outer.shrink(STROKE);
        let edit_resp = ui
            .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.set_min_size(inner.size());
                ui.add(
                    TextEdit::singleline(&mut hex)
                        .desired_width(inner.width())
                        .margin(Margin::symmetric(4, 0))
                        .frame(Frame::NONE)
                        .font(egui::TextStyle::Monospace)
                        .hint_text("#RRGGBBAA")
                        .text_color(t.text),
                )
            })
            .inner;

        let emphasize = edit_resp.hovered() || edit_resp.has_focus();
        paint_control_stroke(ui, outer, true, emphasize);

        if edit_resp.changed() {
            if let Some(parsed) = parse_hex(&hex) {
                *color = parsed;
                changed = true;
            }
        }

        let mut out = picker.union(edit_resp);
        if changed {
            out.mark_changed();
        }
        out
    });

    resp.inner
}

fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.trim().trim_start_matches('#');
    match s.len() {
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            Some(Color32::from_rgb(r, g, b))
        }
        8 => {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            let a = u8::from_str_radix(&s[6..8], 16).ok()?;
            Some(Color32::from_rgba_unmultiplied(r, g, b, a))
        }
        _ => None,
    }
}

//! Themed combo / dropdown.
//!
//! When there are more than [`MAX_PLAIN`] options, the popup shows a filter
//! field and a scroll area. Otherwise every option is listed with no chrome.

use egui::{
    text::{LayoutJob, TextWrapping},
    Align2, Color32, ComboBox, Id, PopupCloseBehavior, Response, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, TextStyle, TextWrapMode, Ui, Vec2,
};

/// Max options shown as a plain list (no search / scroll). Above this, the
/// popup adds a filter TextEdit and a vertical ScrollArea.
pub const MAX_PLAIN: usize = 8;

/// How many option rows to keep visible in the filtered scroll viewport.
/// Chosen so the popup feels roomy (~12–16 rows / ~280–360px at typical heights).
const SCROLL_VISIBLE_ROWS: usize = 14;

/// Dropdown selecting an index into `options`. Disabled = dimmed + non-interactive.
pub fn combo(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    selected: &mut usize,
    options: &[&str],
    enabled: bool,
) -> Response {
    let t = crate::default_theme();
    if options.is_empty() {
        return ui.label(egui::RichText::new("(empty)").color(t.text_dim));
    }
    if *selected >= options.len() {
        *selected = 0;
    }

    let id = Id::new(id_salt);
    let label = options[*selected];
    // Parent combo button width — available_width capped (user requested).
    let width = ui.available_width().min(200.0).max(80.0);
    let row_h = ui.spacing().interact_size.y.max(t.control_height);
    let use_filter = options.len() > MAX_PLAIN;
    let spacing_y = ui.spacing().item_spacing.y;

    // ComboBox::height() is the *popup* ScrollArea max height (not the button).
    // Theme sets spacing.combo_height = control_height * 6 (~120px), which is too
    // short for filter + many rows — override explicitly.
    let popup_height = if use_filter {
        // Filter row + visible scroll rows + gaps (outer ComboBox ScrollArea
        // must not clip our inner filter + ScrollArea).
        row_h * (SCROLL_VISIBLE_ROWS + 1) as f32 + spacing_y * 3.0
    } else {
        // Fit every plain option with no scrollbar.
        let n = options.len().max(1) as f32;
        row_h * n + spacing_y * (n - 1.0).max(0.0) + spacing_y
    };

    let mut changed = false;
    let inner = ui.add_enabled_ui(enabled, |ui| {
        // CloseOnClickOutside: filter TextEdit clicks stay inside the popup and
        // must not dismiss it. Option picks call ui.close() below.
        let mut resp = ComboBox::from_id_salt(id)
            .selected_text(egui::RichText::new(label).color(if enabled {
                t.text
            } else {
                t.text_dim
            }))
            .width(width)
            .height(popup_height)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show_ui(ui, |ui| {
                // Lock popup content to the trigger width. ComboBox only passes
                // Area::default_width (a floor); without a max, long labels /
                // available_width().max(width) grow the menu past the button.
                // Also override ComboBox's TextWrapMode::Extend (which expands).
                ui.set_width(width);
                ui.set_min_width(width);
                ui.set_max_width(width);
                ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                let font = TextStyle::Button.resolve(ui.style());

                let filter_id = id.with("combo_filter");
                let mut filter = if use_filter {
                    ui.ctx()
                        .data_mut(|d| d.get_temp::<String>(filter_id).unwrap_or_default())
                } else {
                    String::new()
                };

                if use_filter {
                    // Fixed-size chrome: 1px Inside stroke, hover only recolors.
                    // Cap to trigger width; shrink if a scrollbar ate space.
                    let fw = ui.available_width().min(width).max(40.0);
                    let fh = row_h;
                    let (frect, _) =
                        ui.allocate_exact_size(egui::Vec2::new(fw, fh), Sense::hover());
                    ui.painter().rect_filled(frect, 0.0, t.bg_input);
                    let finner = frect.shrink(1.0);
                    let fresp = ui
                        .scope_builder(egui::UiBuilder::new().max_rect(finner), |ui| {
                            ui.set_min_size(finner.size());
                            ui.set_max_size(finner.size());
                            ui.add(
                                TextEdit::singleline(&mut filter)
                                    .hint_text(
                                        egui::RichText::new("Filter…").color(t.text_dim),
                                    )
                                    .desired_width(finner.width())
                                    .margin(egui::Margin::symmetric(4, 0))
                                    .frame(egui::Frame::NONE)
                                    .text_color(t.text),
                            )
                        })
                        .inner;
                    let fborder = if fresp.hovered() || fresp.has_focus() {
                        t.border_focus
                    } else {
                        t.border
                    };
                    ui.painter().rect_stroke(
                        frect,
                        0.0,
                        Stroke::new(1.0, fborder),
                        StrokeKind::Inside,
                    );
                    ui.ctx().data_mut(|d| d.insert_temp(filter_id, filter.clone()));
                }

                let filter_lower = filter.to_lowercase();
                let visible: Vec<usize> = options
                    .iter()
                    .enumerate()
                    .filter(|(_, opt)| {
                        !use_filter
                            || filter_lower.is_empty()
                            || opt.to_lowercase().contains(&filter_lower)
                    })
                    .map(|(i, _)| i)
                    .collect();

                let mut paint_rows = |ui: &mut Ui| {
                    // Stay within trigger width; shrink when a scrollbar is present.
                    let row_w = ui.available_width().min(width);
                    if visible.is_empty() {
                        ui.label(egui::RichText::new("(no match)").color(t.text_dim));
                        return;
                    }
                    for i in visible.iter().copied() {
                        let opt = options[i];
                        let is_sel = *selected == i;
                        let (rect, r) =
                            ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click());

                        if ui.is_rect_visible(rect) {
                            // Always paint 1px Inside stroke (idle/hover/selected).
                            // Only color/fill change — allocated size never moves.
                            let (fill, border) = if is_sel {
                                (t.bg_selected, t.accent)
                            } else if r.hovered() {
                                (t.bg_hover, t.border_focus)
                            } else {
                                (Color32::TRANSPARENT, Color32::TRANSPARENT)
                            };

                            if fill != Color32::TRANSPARENT {
                                ui.painter().rect_filled(rect, 0.0, fill);
                            }
                            ui.painter().rect_stroke(
                                rect,
                                0.0,
                                Stroke::new(1.0, border),
                                StrokeKind::Inside,
                            );

                            // Truncate long labels with ellipsis — never widen popup.
                            let text_max_w = (rect.width() - 12.0).max(8.0);
                            let mut job =
                                LayoutJob::simple_singleline(opt.to_owned(), font.clone(), t.text);
                            job.wrap = TextWrapping::truncate_at_width(text_max_w);
                            let galley = ui.painter().layout_job(job);
                            let text_pos = Align2::LEFT_CENTER.anchor_size(
                                rect.left_center() + Vec2::new(6.0, 0.0),
                                galley.size(),
                            );
                            ui.painter().galley(text_pos.min, galley, t.text);
                        }

                        if r.clicked() {
                            *selected = i;
                            changed = true;
                            // Clear filter after a pick so the next open starts fresh.
                            if use_filter {
                                ui.ctx().data_mut(|d| d.insert_temp(filter_id, String::new()));
                            }
                            // CloseOnClickOutside does not dismiss on inside clicks —
                            // close explicitly when an option is chosen.
                            ui.close();
                        }
                    }
                };

                if use_filter {
                    ScrollArea::vertical()
                        .max_height(row_h * SCROLL_VISIBLE_ROWS as f32)
                        .max_width(width)
                        .show(ui, |ui| paint_rows(ui));
                } else {
                    paint_rows(ui);
                }
            });
        if changed {
            resp.response.mark_changed();
        }
        resp.response
    });
    inner.inner
}

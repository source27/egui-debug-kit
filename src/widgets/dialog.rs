//! Modal dialogs: confirm, alert, danger confirm, prompt.
//!
//! Built on [`egui::Modal`] (backdrop blocks input; Esc / backdrop click closes).

use egui::{Color32, Context, CornerRadius, Frame, Id, Key, Label, Margin, Modal, RichText, Stroke};

use super::{danger_button, primary_button, secondary_button, text_field};

#[derive(Clone, Copy)]
enum DialogKind {
    Confirm,
    Alert,
    DangerConfirm,
    Prompt,
}

/// Confirm dialog: Cancel + OK. Returns `true` the frame OK is pressed.
pub fn confirm(ctx: &Context, open: &mut bool, title: &str, message: &str) -> bool {
    show_dialog(ctx, open, title, message, None, DialogKind::Confirm)
}

/// Alert dialog: single OK. Returns `true` the frame OK closes it.
pub fn alert(ctx: &Context, open: &mut bool, title: &str, message: &str) -> bool {
    show_dialog(ctx, open, title, message, None, DialogKind::Alert)
}

/// Danger confirm: Cancel + danger OK. Returns `true` the frame OK is pressed.
pub fn danger_confirm(ctx: &Context, open: &mut bool, title: &str, message: &str) -> bool {
    show_dialog(ctx, open, title, message, None, DialogKind::DangerConfirm)
}

/// Prompt dialog: message + text field + Cancel/OK.
/// Returns `true` the frame OK is pressed (`text` holds the entered value).
pub fn prompt(
    ctx: &Context,
    open: &mut bool,
    title: &str,
    message: &str,
    text: &mut String,
) -> bool {
    show_dialog(ctx, open, title, message, Some(text), DialogKind::Prompt)
}

fn dialog_frame() -> Frame {
    let t = crate::default_theme();
    Frame::new()
        .inner_margin(Margin::same(10))
        .corner_radius(CornerRadius::ZERO)
        .fill(t.bg_panel)
        .stroke(Stroke::new(1.0, t.border_strong))
        .shadow(egui::Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(120),
        })
}

fn kind_tag(kind: DialogKind) -> &'static str {
    match kind {
        DialogKind::Confirm => "confirm",
        DialogKind::Alert => "alert",
        DialogKind::DangerConfirm => "danger",
        DialogKind::Prompt => "prompt",
    }
}

fn show_dialog(
    ctx: &Context,
    open: &mut bool,
    title: &str,
    message: &str,
    mut prompt_text: Option<&mut String>,
    kind: DialogKind,
) -> bool {
    if !*open {
        return false;
    }

    let t = crate::default_theme();
    let id = Id::new("egui_debug_kit/dialog")
        .with(title)
        .with(kind_tag(kind));
    let focus_once_id = id.with("focus_once");

    let mut confirmed = false;
    let mut dismiss = false;

    let modal = Modal::new(id)
        .backdrop_color(Color32::from_black_alpha(140))
        .frame(dialog_frame());

    let response = modal.show(ctx, |ui| {
        ui.set_min_width(280.0);
        ui.set_max_width(360.0);

        ui.add(Label::new(RichText::new(title).strong().color(t.text_bright)).selectable(false));
        ui.add_space(t.space_md);
        ui.label(RichText::new(message).color(t.text));

        if matches!(kind, DialogKind::Prompt) {
            ui.add_space(t.space_md);
            if let Some(text) = prompt_text.as_mut() {
                let resp = text_field(ui, text, true);
                let need_focus = ui.ctx().data_mut(|d| {
                    let seen = d.get_temp::<bool>(focus_once_id).unwrap_or(false);
                    if !seen {
                        d.insert_temp(focus_once_id, true);
                        true
                    } else {
                        false
                    }
                });
                if need_focus {
                    resp.request_focus();
                }
                if resp.has_focus()
                    && ui.input(|i| i.key_pressed(Key::Enter))
                    && !ui.input(|i| i.modifiers.any())
                {
                    confirmed = true;
                }
            }
        }

        ui.add_space(t.space_lg);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                match kind {
                    DialogKind::Alert => {
                        if primary_button(ui, "确定", true).clicked() {
                            confirmed = true;
                        }
                    }
                    DialogKind::Confirm => {
                        if primary_button(ui, "确定", true).clicked() {
                            confirmed = true;
                        }
                        if secondary_button(ui, "取消", true).clicked() {
                            dismiss = true;
                        }
                    }
                    DialogKind::DangerConfirm => {
                        if danger_button(ui, "删除", true).clicked() {
                            confirmed = true;
                        }
                        if secondary_button(ui, "取消", true).clicked() {
                            dismiss = true;
                        }
                    }
                    DialogKind::Prompt => {
                        if primary_button(ui, "确定", true).clicked() {
                            confirmed = true;
                        }
                        if secondary_button(ui, "取消", true).clicked() {
                            dismiss = true;
                        }
                    }
                }
            });
        });
    });

    if confirmed {
        ctx.data_mut(|d| {
            d.remove::<bool>(focus_once_id);
        });
        *open = false;
        return true;
    }
    if dismiss || response.should_close() {
        ctx.data_mut(|d| {
            d.remove::<bool>(focus_once_id);
        });
        *open = false;
    }
    false
}

//! Toast notifications: bottom-right stack, auto-dismiss with fade.

use egui::{
    Align2, Area, Color32, Context, Frame, Id, Label, Margin, Order, RichText, Sense, Stroke, Vec2,
};

const HOST_ID: &str = "egui_debug_kit/toast_host";
const DEFAULT_DURATION: f64 = 2.5;
const FADE_SECS: f64 = 0.4;
const MAX_VISIBLE: usize = 6;
const EDGE: Vec2 = Vec2::new(12.0, 12.0);
const GAP: f32 = 6.0;
const MAX_WIDTH: f32 = 300.0;

/// Visual / semantic kind for a toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastKind {
    #[default]
    Info,
    Success,
    Error,
}

impl ToastKind {
    fn accent(self) -> Color32 {
        let t = crate::default_theme();
        match self {
            ToastKind::Info => t.accent_cyan,
            ToastKind::Success => t.success,
            ToastKind::Error => t.danger,
        }
    }

    fn tag(self) -> Option<&'static str> {
        match self {
            ToastKind::Info => None,
            ToastKind::Success => Some("成功"),
            ToastKind::Error => Some("错误"),
        }
    }
}

#[derive(Clone)]
struct ToastEntry {
    id: u64,
    text: String,
    kind: ToastKind,
    /// Absolute time (`ctx.input(|i| i.time)`) when pushed.
    created: f64,
    duration: f64,
}

#[derive(Clone, Default)]
struct ToastQueue {
    next_id: u64,
    entries: Vec<ToastEntry>,
}

/// Toast queue stored in [`Context`] temp data.
///
/// Push with [`toast`] / [`toast_success`] / [`toast_error`] / [`ToastHost::push`],
/// then call [`ToastHost::show`] once per frame.
pub struct ToastHost;

impl ToastHost {
    /// Push a toast (default duration ~2.5s).
    pub fn push(ctx: &Context, kind: ToastKind, text: impl Into<String>) {
        Self::push_with_duration(ctx, kind, text, DEFAULT_DURATION);
    }

    /// Push a toast with a custom lifetime in seconds.
    pub fn push_with_duration(
        ctx: &Context,
        kind: ToastKind,
        text: impl Into<String>,
        duration: f64,
    ) {
        let now = ctx.input(|i| i.time);
        ctx.data_mut(|d| {
            let q = d.get_temp_mut_or_default::<ToastQueue>(Id::new(HOST_ID));
            let id = q.next_id;
            q.next_id = q.next_id.wrapping_add(1);
            q.entries.push(ToastEntry {
                id,
                text: text.into(),
                kind,
                created: now,
                duration: duration.max(0.2),
            });
            if q.entries.len() > MAX_VISIBLE {
                let drop_n = q.entries.len() - MAX_VISIBLE;
                q.entries.drain(0..drop_n);
            }
        });
        ctx.request_repaint();
    }

    /// Draw and age all toasts. Call once per frame (e.g. end of `App::ui`).
    pub fn show(ctx: &Context) {
        let now = ctx.input(|i| i.time);

        let entries: Vec<ToastEntry> = ctx.data_mut(|d| {
            let q = d.get_temp_mut_or_default::<ToastQueue>(Id::new(HOST_ID));
            q.entries.retain(|e| now - e.created < e.duration);
            q.entries.clone()
        });

        if entries.is_empty() {
            return;
        }

        // Keep animating fade / expiry.
        ctx.request_repaint();

        let t = crate::default_theme();
        let mut offset = Vec2::new(-EDGE.x, -EDGE.y);
        let mut dismissed: Vec<u64> = Vec::new();

        // Newest at the bottom (closest to the corner).
        for entry in entries.iter().rev() {
            let remaining = entry.duration - (now - entry.created);
            let fade = if remaining < FADE_SECS {
                (remaining / FADE_SECS).clamp(0.0, 1.0) as f32
            } else {
                1.0
            };

            let accent = with_alpha(entry.kind.accent(), fade);
            let bg = with_alpha(t.bg_panel_raised, fade);
            let border = with_alpha(t.border_strong, fade);
            let text_c = with_alpha(t.text_bright, fade);

            let area_id = Id::new(HOST_ID).with("item").with(entry.id);
            let response = Area::new(area_id)
                .order(Order::Tooltip)
                .anchor(Align2::RIGHT_BOTTOM, offset)
                .interactable(true)
                .sense(Sense::click())
                .show(ctx, |ui| {
                    Frame::new()
                        .inner_margin(Margin::symmetric(10, 8))
                        .corner_radius(0.0)
                        .fill(bg)
                        .stroke(Stroke::new(1.0, border))
                        .shadow(egui::Shadow {
                            offset: [0, 2],
                            blur: 10,
                            spread: 0,
                            color: Color32::from_black_alpha((90.0 * fade) as u8),
                        })
                        .show(ui, |ui| {
                            ui.set_max_width(MAX_WIDTH);
                            ui.horizontal(|ui| {
                                let bar_h = ui.spacing().interact_size.y.max(18.0);
                                let (bar_rect, _) =
                                    ui.allocate_exact_size(Vec2::new(3.0, bar_h), Sense::hover());
                                ui.painter().rect_filled(bar_rect, 0.0, accent);

                                ui.add_space(6.0);
                                ui.vertical(|ui| {
                                    if let Some(tag) = entry.kind.tag() {
                                        ui.add(
                                            Label::new(
                                                RichText::new(tag)
                                                    .color(accent)
                                                    .size(t.font_size_sm)
                                                    .strong(),
                                            )
                                            .selectable(false),
                                        );
                                    }
                                    ui.add(
                                        Label::new(RichText::new(&entry.text).color(text_c))
                                            .selectable(false),
                                    );
                                });
                            });
                        });
                });

            if response.response.clicked() {
                dismissed.push(entry.id);
            }

            offset.y -= response.response.rect.height() + GAP;
        }

        if !dismissed.is_empty() {
            ctx.data_mut(|d| {
                let q = d.get_temp_mut_or_default::<ToastQueue>(Id::new(HOST_ID));
                q.entries.retain(|e| !dismissed.contains(&e.id));
            });
        }
    }
}

fn with_alpha(c: Color32, a: f32) -> Color32 {
    let a = a.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * a) as u8)
}

/// Info toast (default ~2.5s). Example: `toast(ctx, "代码已重新加载")`.
pub fn toast(ctx: &Context, text: impl Into<String>) {
    ToastHost::push(ctx, ToastKind::Info, text);
}

/// Success-styled toast.
pub fn toast_success(ctx: &Context, text: impl Into<String>) {
    ToastHost::push(ctx, ToastKind::Success, text);
}

/// Error-styled toast.
pub fn toast_error(ctx: &Context, text: impl Into<String>) {
    ToastHost::push(ctx, ToastKind::Error, text);
}

/// Toast with an explicit [`ToastKind`].
pub fn toast_kind(ctx: &Context, kind: ToastKind, text: impl Into<String>) {
    ToastHost::push(ctx, kind, text);
}

/// Draw and age toasts — alias for [`ToastHost::show`].
pub fn show_toasts(ctx: &Context) {
    ToastHost::show(ctx);
}

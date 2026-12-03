//! Themed right-click context menu (square rows, Inside hover stroke).

use egui::{
    text::{LayoutJob, TextWrapping},
    Color32, Id, InnerResponse, Response, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2,
};

/// Popup width floor / ceiling. egui's context_menu Area reports a huge
/// `available_width`; without a max, rows that allocate that width stretch
/// across half the screen.
const MENU_MIN_W: f32 = 96.0;
const MENU_MAX_W: f32 = 180.0;
/// Left + right text inset inside a row.
const TEXT_PAD_X: f32 = 16.0;

fn menu_w_id(trigger: Id) -> Id {
    trigger.with("egui_debug_kit_ctx_menu_w")
}

fn menu_acc_id(ui: &Ui) -> Id {
    // Layer is stable for every row inside the open popup (unlike ui.id()).
    Id::new("egui_debug_kit_ctx_menu_acc").with(ui.layer_id())
}

/// Attach a themed context menu to `response` (opens on secondary click).
///
/// Prefer [`menu_item`] / [`menu_separator`] inside the closure so rows match
/// the rest of the kit (no layout grow on hover).
pub fn context_menu(
    response: &Response,
    add_contents: impl FnOnce(&mut Ui),
) -> Option<InnerResponse<()>> {
    let w_id = menu_w_id(response.id);

    response.context_menu(|ui| {
        let t = crate::default_theme();
        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
        ui.spacing_mut().menu_margin = egui::Margin::same(t.space_sm as i8);
        ui.style_mut().visuals.widgets.hovered.expansion = 0.0;
        ui.style_mut().visuals.widgets.active.expansion = 0.0;

        let target = ui
            .ctx()
            .data(|d| d.get_temp::<f32>(w_id))
            .unwrap_or(MENU_MIN_W)
            .clamp(MENU_MIN_W, MENU_MAX_W);
        ui.set_min_width(target);
        ui.set_max_width(MENU_MAX_W);

        // Accumulate this frame's needed width from each row's label.
        let acc_id = menu_acc_id(ui);
        ui.ctx().data_mut(|d| d.insert_temp(acc_id, MENU_MIN_W));

        add_contents(ui);

        let acc = ui
            .ctx()
            .data(|d| d.get_temp::<f32>(acc_id))
            .unwrap_or(MENU_MIN_W)
            .clamp(MENU_MIN_W, MENU_MAX_W);
        ui.ctx().data_mut(|d| d.insert_temp(w_id, acc));
        if (acc - target).abs() > 0.5 {
            ui.ctx().request_repaint();
        }
    })
}

fn note_needed_width(ui: &Ui, text_w: f32) {
    let acc_id = menu_acc_id(ui);
    let needed = (text_w + TEXT_PAD_X).clamp(MENU_MIN_W, MENU_MAX_W);
    ui.ctx().data_mut(|d| {
        let cur = d.get_temp::<f32>(acc_id).unwrap_or(MENU_MIN_W);
        d.insert_temp(acc_id, cur.max(needed));
    });
}

/// One selectable menu row. Returns the row [`Response`] (check `.clicked()`).
///
/// Hover paints fill + 1px Inside focus stroke without growing layout.
/// Clicking an enabled item also closes the menu (`ui.close()`).
pub fn menu_item(ui: &mut Ui, text: &str) -> Response {
    menu_item_enabled(ui, text, true)
}

/// Like [`menu_item`], but can be dimmed / non-interactive.
pub fn menu_item_enabled(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    let t = crate::default_theme();
    let row_h = ui.spacing().interact_size.y.max(t.control_height);
    let font = TextStyle::Button.resolve(ui.style());

    // Measure untruncated label so the popup can shrink-to-fit next frame.
    let measure = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE);
    note_needed_width(ui, measure.size().x);

    // After context_menu's set_max_width, available_width is capped (~content).
    let width = ui.available_width().clamp(MENU_MIN_W, MENU_MAX_W);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, row_h), sense);

    if ui.is_rect_visible(rect) {
        let (fill, border, fg) = if !enabled {
            (Color32::TRANSPARENT, Color32::TRANSPARENT, t.text_dim)
        } else if resp.is_pointer_button_down_on() {
            (t.bg_pressed, t.border_focus, t.text_bright)
        } else if resp.hovered() {
            (t.bg_hover, t.border_focus, t.text_bright)
        } else {
            (Color32::TRANSPARENT, Color32::TRANSPARENT, t.text)
        };

        if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(rect, 0.0, fill);
        }
        ui.painter()
            .rect_stroke(rect, 0.0, Stroke::new(1.0, border), StrokeKind::Inside);

        let text_max_w = (rect.width() - TEXT_PAD_X).max(8.0);
        let mut job = LayoutJob::simple_singleline(text.to_owned(), font, fg);
        job.wrap = TextWrapping::truncate_at_width(text_max_w);
        let galley = ui.painter().layout_job(job);
        let text_pos = egui::Align2::LEFT_CENTER.anchor_size(
            rect.left_center() + Vec2::new(8.0, 0.0),
            galley.size(),
        );
        ui.painter().galley(text_pos.min, galley, fg);
    }

    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if enabled && resp.clicked() {
        ui.close();
    }
    resp
}

/// Thin separator between menu groups.
pub fn menu_separator(ui: &mut Ui) {
    let t = crate::default_theme();
    let w = ui.available_width().clamp(MENU_MIN_W, MENU_MAX_W);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, t.space_md + 1.0), Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, t.border_subtle));
}

/// Non-interactive section header inside a menu.
pub fn menu_label(ui: &mut Ui, text: &str) {
    let t = crate::default_theme();
    let row_h = (ui.spacing().interact_size.y.max(t.control_height) * 0.85).max(16.0);
    let font = TextStyle::Small.resolve(ui.style());

    let measure = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE);
    note_needed_width(ui, measure.size().x);

    let width = ui.available_width().clamp(MENU_MIN_W, MENU_MAX_W);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::hover());
    if ui.is_rect_visible(rect) {
        let text_max_w = (rect.width() - TEXT_PAD_X).max(8.0);
        let mut job = LayoutJob::simple_singleline(text.to_owned(), font, t.text_muted);
        job.wrap = TextWrapping::truncate_at_width(text_max_w);
        let galley = ui.painter().layout_job(job);
        let text_pos = egui::Align2::LEFT_CENTER.anchor_size(
            rect.left_center() + Vec2::new(8.0, 0.0),
            galley.size(),
        );
        ui.painter().galley(text_pos.min, galley, t.text_muted);
    }
}

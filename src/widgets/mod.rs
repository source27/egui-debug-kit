//! Inspector-style widgets (Tweeq-inspired interactions, square chrome).

mod buttons;
mod chrome;
mod choice;
mod color_edit;
mod combo;
mod context_menu;
mod dialog;
mod drag;
mod foldout;
mod hotkey_bar;
mod labels;
mod progress;
mod search;
mod separator;
mod size;
mod slider;
mod status;
mod stepper;
mod tabs;
mod text;
mod toast;
mod toggle;
mod toolbar;
mod tooltip;
mod tree;
mod vec3;

pub use buttons::{danger_button, ghost_button, primary_button, secondary_button};
pub use choice::{checkbox_row, radio_row};
pub use color_edit::color_edit;
pub use combo::{combo, MAX_PLAIN};
pub use context_menu::{context_menu, menu_item, menu_item_enabled, menu_label, menu_separator};
pub use dialog::{alert, confirm, danger_confirm, prompt};
pub use drag::{drag_f32, DragF32Options};
pub use foldout::foldout_section;
pub use hotkey_bar::hotkey_bar;
pub use labels::{accent_label, label_muted};
pub use progress::{progress_bar, progress_bar_ex, spinner, spinner_with_label};
pub use search::search_field;
pub use separator::separator;
pub use size::size_field;
pub use slider::slider_f32;
pub use status::{status_chip, StatusKind};
pub use stepper::{stepper_f32, stepper_i32};
pub use tabs::tabs;
pub use text::{multiline, text_field};
pub use toast::{show_toasts, toast, toast_error, toast_kind, toast_success, ToastHost, ToastKind};
pub use toggle::toggle_row;
pub use toolbar::toolbar;
pub use tooltip::{tooltip, tooltip_always};
pub use tree::tree_node;
pub use vec3::{vec3_field, Vec3};

/// Field row: muted label | contents.
pub fn field_row(ui: &mut egui::Ui, label: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_width(ui.available_width());
        ui.add_sized(
            [72.0, ui.spacing().interact_size.y],
            egui::Label::new(
                egui::RichText::new(label).color(crate::default_theme().text_muted),
            ),
        );
        add_contents(ui);
    });
}

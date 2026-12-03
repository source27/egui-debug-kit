//! # egui_debug_kit
//!
//! Compact square-corner egui widgets for floating in-game debug windows.

#![forbid(unsafe_code)]

pub mod fonts;
pub mod theme;
pub mod widgets;
pub mod window_persist;

pub use fonts::install_cjk_fonts;
pub use theme::{apply_theme, apply_theme_with, default_theme, DebugTheme, EditorTheme};
pub use widgets::{
    accent_label, alert, checkbox_row, color_edit, combo, confirm, context_menu, danger_button,
    danger_confirm, drag_f32, field_row, foldout_section, ghost_button, hotkey_bar, label_muted,
    menu_item, menu_item_enabled, menu_label, menu_separator, multiline, primary_button,
    progress_bar, progress_bar_ex, prompt, radio_row, search_field, secondary_button, separator,
    show_toasts, size_field, slider_f32, spinner, spinner_with_label, status_chip, stepper_f32,
    stepper_i32, tabs, text_field, toast, toast_error, toast_kind, toast_success, toggle_row,
    toolbar, tooltip, tooltip_always, tree_node, vec3_field, DragF32Options, StatusKind,
    ToastHost, ToastKind, Vec3, MAX_PLAIN,
};
pub use window_persist::{
    debug_window, is_debug_window_title_dragging, show_debug_window, DebugUiLayout, LayoutStore, WindowLayout,
};

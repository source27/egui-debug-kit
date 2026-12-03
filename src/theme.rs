//! Dark Inspector theme — compact, square, modern hierarchy + clear press feedback.

use egui::{Color32, CornerRadius, FontId, Stroke, Style, TextStyle, Visuals};

/// Design tokens for floating debug windows.
///
/// **radius = 0**, dense spacing, raised controls over deeper window chrome.
#[derive(Debug, Clone)]
pub struct DebugTheme {
    pub bg_app: Color32,
    pub bg_panel: Color32,
    pub bg_panel_raised: Color32,
    pub bg_input: Color32,
    pub bg_hover: Color32,
    pub bg_pressed: Color32,
    pub bg_active: Color32,
    pub bg_selected: Color32,
    pub bg_titlebar: Color32,
    pub bg_toolbar: Color32,
    pub bg_scrub_bar: Color32,

    pub border: Color32,
    pub border_subtle: Color32,
    pub border_focus: Color32,
    pub border_strong: Color32,

    pub text: Color32,
    pub text_muted: Color32,
    pub text_bright: Color32,
    pub text_dim: Color32,
    pub text_accent: Color32,
    pub text_warn: Color32,
    pub text_error: Color32,
    pub text_link: Color32,

    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub accent_cyan: Color32,
    pub danger: Color32,
    pub danger_hover: Color32,
    pub danger_pressed: Color32,
    pub success: Color32,
    pub warning: Color32,

    pub axis_x: Color32,
    pub axis_y: Color32,
    pub axis_z: Color32,

    pub radius: f32,
    pub radius_lg: f32,
    pub control_height: f32,
    pub font_size: f32,
    pub font_size_sm: f32,
    pub space_xs: f32,
    pub space_sm: f32,
    pub space_md: f32,
    pub space_lg: f32,
}

/// Compatibility alias — prefer [`DebugTheme`].
pub type EditorTheme = DebugTheme;

impl Default for DebugTheme {
    fn default() -> Self {
        Self {
            // Deeper chrome, raised controls
            bg_app: Color32::from_rgb(0x12, 0x12, 0x14),
            bg_panel: Color32::from_rgb(0x1c, 0x1c, 0x1f),
            bg_panel_raised: Color32::from_rgb(0x2a, 0x2a, 0x2e),
            bg_input: Color32::from_rgb(0x16, 0x16, 0x18),
            bg_hover: Color32::from_rgb(0x38, 0x38, 0x3e),
            bg_pressed: Color32::from_rgb(0x14, 0x14, 0x16),
            bg_active: Color32::from_rgb(0x0a, 0x4a, 0x78),
            bg_selected: Color32::from_rgb(0x0e, 0x63, 0x9c),
            bg_titlebar: Color32::from_rgb(0x22, 0x22, 0x26),
            bg_toolbar: Color32::from_rgb(0x24, 0x24, 0x28),
            bg_scrub_bar: Color32::from_rgba_unmultiplied(0x00, 0x7a, 0xcc, 55),

            border: Color32::from_rgb(0x48, 0x48, 0x4e),
            border_subtle: Color32::from_rgb(0x2e, 0x2e, 0x32),
            border_focus: Color32::from_rgb(0x3d, 0xb4, 0xff),
            border_strong: Color32::from_rgb(0x5a, 0x5a, 0x62),

            text: Color32::from_rgb(0xd4, 0xd4, 0xd8),
            text_muted: Color32::from_rgb(0x8b, 0x8b, 0x93),
            text_bright: Color32::from_rgb(0xff, 0xff, 0xff),
            text_dim: Color32::from_rgb(0x5c, 0x5c, 0x64),
            text_accent: Color32::from_rgb(0x5e, 0xd4, 0xc0),
            text_warn: Color32::from_rgb(0xe8, 0xe0, 0x9a),
            text_error: Color32::from_rgb(0xff, 0x8a, 0x78),
            text_link: Color32::from_rgb(0x5a, 0xb0, 0xff),

            accent: Color32::from_rgb(0x1a, 0x8c, 0xe0),
            accent_hover: Color32::from_rgb(0x3a, 0xa8, 0xf0),
            accent_pressed: Color32::from_rgb(0x0e, 0x5f, 0xa0),
            accent_cyan: Color32::from_rgb(0x4f, 0xc1, 0xff),
            danger: Color32::from_rgb(0xd4, 0x45, 0x2a),
            danger_hover: Color32::from_rgb(0xf0, 0x5a, 0x38),
            danger_pressed: Color32::from_rgb(0xa0, 0x30, 0x18),
            success: Color32::from_rgb(0x3d, 0xd6, 0xb0),
            warning: Color32::from_rgb(0xe0, 0xb8, 0x00),

            axis_x: Color32::from_rgb(0xe0, 0x55, 0x45),
            axis_y: Color32::from_rgb(0x7a, 0xc0, 0x3e),
            axis_z: Color32::from_rgb(0x4a, 0x9a, 0xe8),

            radius: 0.0,
            radius_lg: 0.0,
            control_height: 20.0,
            font_size: 12.0,
            font_size_sm: 11.0,
            space_xs: 1.0,
            space_sm: 2.0,
            space_md: 4.0,
            space_lg: 6.0,
        }
    }
}

impl DebugTheme {
    pub fn to_style(&self) -> Style {
        let mut style = Style::default();
        style.visuals = self.to_visuals();

        style.spacing.item_spacing = egui::vec2(self.space_md, self.space_sm);
        style.spacing.button_padding = egui::vec2(8.0, 3.0);
        style.spacing.interact_size = egui::vec2(40.0, self.control_height);
        style.spacing.indent = 12.0;
        style.spacing.window_margin = egui::Margin::symmetric(8, 6);
        style.spacing.menu_margin = egui::Margin::same(self.space_sm as i8);
        style.spacing.combo_height = self.control_height * 6.0;
        style.spacing.slider_width = 100.0;

        let zero = CornerRadius::ZERO;
        style.visuals.window_corner_radius = zero;
        style.visuals.menu_corner_radius = zero;
        style.visuals.widgets.noninteractive.corner_radius = zero;
        style.visuals.widgets.inactive.corner_radius = zero;
        style.visuals.widgets.hovered.corner_radius = zero;
        style.visuals.widgets.active.corner_radius = zero;
        style.visuals.widgets.open.corner_radius = zero;

        style.text_styles.insert(TextStyle::Body, FontId::proportional(self.font_size));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(self.font_size));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(self.font_size_sm));
        style.text_styles.insert(TextStyle::Heading, FontId::proportional(self.font_size + 1.0));
        style.text_styles.insert(TextStyle::Monospace, FontId::monospace(self.font_size_sm));

        style
    }

    pub fn to_visuals(&self) -> Visuals {
        let mut v = Visuals::dark();

        v.dark_mode = true;
        v.override_text_color = Some(self.text);
        v.extreme_bg_color = self.bg_input;
        v.text_edit_bg_color = Some(self.bg_input);
        v.faint_bg_color = self.bg_panel_raised;
        v.code_bg_color = self.bg_input;
        v.window_fill = self.bg_panel;
        v.panel_fill = self.bg_app;
        v.window_stroke = Stroke::new(1.0, self.border_strong);
        v.hyperlink_color = self.text_link;
        v.warn_fg_color = self.text_warn;
        v.error_fg_color = self.text_error;
        v.selection.bg_fill = self.bg_selected;
        v.selection.stroke = Stroke::new(1.0, self.accent);

        // Clear inactive / hover / pressed hierarchy for egui widgets
        v.widgets.noninteractive.bg_fill = self.bg_panel;
        v.widgets.noninteractive.weak_bg_fill = self.bg_panel_raised;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border_subtle);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text);
        v.widgets.noninteractive.expansion = 0.0;

        // All interactive states: identical stroke WIDTH (1.0) and expansion 0.
        // Hover/focus only recolors the stroke — egui TextEdit/Button margin math
        // stays stable and painted strokes use StrokeKind::Inside.
        v.widgets.inactive.bg_fill = self.bg_panel_raised;
        v.widgets.inactive.weak_bg_fill = self.bg_panel_raised;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text);
        v.widgets.inactive.expansion = 0.0;

        v.widgets.hovered.bg_fill = self.bg_hover;
        v.widgets.hovered.weak_bg_fill = self.bg_hover;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, self.border_focus);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_bright);
        v.widgets.hovered.expansion = 0.0;

        // Pressed = darker inset feel
        v.widgets.active.bg_fill = self.bg_pressed;
        v.widgets.active.weak_bg_fill = self.bg_pressed;
        v.widgets.active.bg_stroke = Stroke::new(1.0, self.accent);
        v.widgets.active.fg_stroke = Stroke::new(1.0, self.text_bright);
        v.widgets.active.expansion = 0.0; // never change layout size on press

        v.widgets.open.bg_fill = self.bg_panel_raised;
        v.widgets.open.weak_bg_fill = self.bg_hover;
        v.widgets.open.bg_stroke = Stroke::new(1.0, self.border_focus);
        v.widgets.open.fg_stroke = Stroke::new(1.0, self.text);
        v.widgets.open.expansion = 0.0;

        v
    }
}

pub fn apply_theme(ctx: &egui::Context) {
    apply_theme_with(ctx, &DebugTheme::default());
}

pub fn apply_theme_with(ctx: &egui::Context, theme: &DebugTheme) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_style_of(egui::Theme::Dark, theme.to_style());
}

pub fn default_theme() -> DebugTheme {
    DebugTheme::default()
}

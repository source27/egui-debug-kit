//! Themed float slider.

use egui::{Response, Slider, Ui};
use std::ops::RangeInclusive;

/// Horizontal float slider. Disabled = dimmed + non-interactive.
pub fn slider_f32(
    ui: &mut Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    enabled: bool,
) -> Response {
    let t = crate::default_theme();
    let slider = Slider::new(value, range)
        .clamping(egui::SliderClamping::Always)
        .show_value(true);
    let resp = ui.add_enabled(enabled, slider);
    if !enabled {
        // Extra dim hint on the value text area via overlay is hard; theme handles most.
        let _ = t;
    }
    resp
}

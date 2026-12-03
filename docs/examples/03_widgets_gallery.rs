//! Copy-paste gallery of major widgets (call from inside a Ui closure).

use egui_debug_kit::*;

#[allow(unused_variables, dead_code)]
pub fn gallery(ctx: &egui::Context, ui: &mut egui::Ui, state: &mut GalleryState) {
    let mut tab = state.tab;
    tabs(ui, &["Basic", "Input", "Misc"], &mut tab);
    state.tab = tab;
    separator(ui);

    match state.tab {
        0 => {
            if primary_button(ui, "Primary", true).clicked() {
                toast_success(ctx, "Code reloaded");
            }
            let _ = secondary_button(ui, "Secondary", true);
            let _ = ghost_button(ui, "Ghost", true);
            let _ = danger_button(ui, "Danger", true);
            toggle_row(ui, "Enabled", &mut state.flag);
            checkbox_row(ui, "Check", &mut state.check, true);
            if radio_row(ui, "A", state.radio == 0, true).clicked() {
                state.radio = 0;
            }
            if radio_row(ui, "B", state.radio == 1, true).clicked() {
                state.radio = 1;
            }
            status_chip(ui, StatusKind::Ready);
        }
        1 => {
            text_field(ui, &mut state.text, true);
            multiline(ui, &mut state.notes, 3, true);
            search_field(ui, &mut state.search);
            let opts: Vec<&str> = state.combo_opts.iter().map(|s| s.as_str()).collect();
            combo(ui, "combo", &mut state.combo_idx, &opts, true);
            slider_f32(ui, &mut state.slider, 0.0..=1.0, true);
            drag_f32(
                ui,
                &mut state.drag,
                DragF32Options {
                    speed: 0.01,
                    min: 0.0,
                    max: 1.0,
                    ..Default::default()
                },
            );
            field_row(ui, "Pos", |ui| {
                vec3_field(ui, &mut state.pos, 0.1);
            });
            color_edit(ui, &mut state.color);
            size_field(ui, &mut state.w, &mut state.h, &mut state.size_locked);
            stepper_f32(ui, &mut state.step_f, 0.5, 0.0..=10.0, true);
            stepper_i32(ui, &mut state.step_i, 1, 0..=16, true);
        }
        _ => {
            progress_bar(ui, state.progress);
            spinner_with_label(ui, "Loading…");
            foldout_section(ui, "Tree", true, |ui| {
                tree_node(ui, "root", "Root", &mut state.tree_open, |ui| {
                    ui.label("child");
                });
            });
            toolbar(ui, |ui| {
                let _ = primary_button(ui, "Play", true);
            });
            let r = ui.label("Right-click");
            context_menu(&r, |ui| {
                menu_label(ui, "Actions");
                menu_separator(ui);
                let _ = menu_item(ui, "Copy");
            });
            let tip = primary_button(ui, "Hover me", true);
            tooltip(tip, "Short help");
            hotkey_bar(ui, &[("Ctrl+S", "Save"), ("`", "Toggle UI")]);

            if primary_button(ui, "Confirm…", true).clicked() {
                state.dlg_confirm = true;
            }
            if confirm(ctx, &mut state.dlg_confirm, "Confirm", "Apply?") {
                toast(ctx, "Confirmed");
            }
            if alert(ctx, &mut state.dlg_alert, "Alert", "Heads up") {
                /* closed */
            }
            if danger_confirm(ctx, &mut state.dlg_danger, "Delete?", "Irreversible") {
                toast_error(ctx, "Deleted");
            }
            if prompt(
                ctx,
                &mut state.dlg_prompt,
                "Rename",
                "Name:",
                &mut state.prompt,
            ) {
                toast_success(ctx, format!("Renamed: {}", state.prompt));
            }
        }
    }
}

pub struct GalleryState {
    pub tab: usize,
    pub flag: bool,
    pub check: bool,
    pub radio: usize,
    pub text: String,
    pub notes: String,
    pub search: String,
    pub combo_opts: Vec<String>,
    pub combo_idx: usize,
    pub slider: f32,
    pub drag: f32,
    pub pos: Vec3,
    pub color: egui::Color32,
    pub w: f32,
    pub h: f32,
    pub size_locked: bool,
    pub step_f: f32,
    pub step_i: i32,
    pub progress: f32,
    pub tree_open: bool,
    pub dlg_confirm: bool,
    pub dlg_alert: bool,
    pub dlg_danger: bool,
    pub dlg_prompt: bool,
    pub prompt: String,
}

impl Default for GalleryState {
    fn default() -> Self {
        Self {
            tab: 0,
            flag: true,
            check: false,
            radio: 0,
            text: "editable".into(),
            notes: "line1\nline2".into(),
            search: String::new(),
            combo_opts: (0..12).map(|i| format!("Item {i}")).collect(),
            combo_idx: 0,
            slider: 0.5,
            drag: 0.2,
            pos: Vec3::new(0.0, 1.0, 0.0),
            color: egui::Color32::from_rgb(0x4f, 0xc1, 0xff),
            w: 1920.0,
            h: 1080.0,
            size_locked: true,
            step_f: 1.0,
            step_i: 4,
            progress: 0.35,
            tree_open: true,
            dlg_confirm: false,
            dlg_alert: false,
            dlg_danger: false,
            dlg_prompt: false,
            prompt: "name".into(),
        }
    }
}

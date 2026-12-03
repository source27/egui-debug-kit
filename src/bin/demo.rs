//! Floating-window gallery with layout persistence.
//! Demo-only: `` ` `` / F1 toggles `ui_visible` inline (engines bind their own keys).

use eframe::egui::{self, Pos2, Vec2};
use egui_debug_kit::{
    accent_label, alert, apply_theme, checkbox_row, color_edit, combo, confirm, context_menu,
    danger_button, danger_confirm, drag_f32, field_row, foldout_section, ghost_button, hotkey_bar,
    install_cjk_fonts, label_muted, menu_item, menu_item_enabled, menu_label, menu_separator,
    multiline, primary_button, progress_bar, prompt, radio_row, search_field, secondary_button,
    separator, show_debug_window, show_toasts, size_field, slider_f32, spinner, spinner_with_label,
    status_chip, stepper_f32, stepper_i32, tabs, text_field, toast, toast_error, toast_success,
    toggle_row, toolbar, tooltip, tree_node, vec3_field,
    DragF32Options, LayoutStore, StatusKind, Vec3, WindowLayout,
};

const ID_GALLERY: &str = "egui_debug_kit/gallery";
const ID_INSPECTOR: &str = "egui_debug_kit/inspector";
const ID_STATS: &str = "egui_debug_kit/stats";
const ID_CONSOLE: &str = "egui_debug_kit/console";

fn default_window_layouts() -> [(&'static str, WindowLayout); 4] {
    [
        (
            ID_GALLERY,
            WindowLayout::new(true, Pos2::new(16.0, 36.0), Vec2::new(400.0, 580.0)),
        ),
        (
            ID_INSPECTOR,
            WindowLayout::new(true, Pos2::new(440.0, 36.0), Vec2::new(340.0, 440.0)),
        ),
        (
            ID_STATS,
            WindowLayout::new(true, Pos2::new(800.0, 36.0), Vec2::new(200.0, 140.0)),
        ),
        (
            ID_CONSOLE,
            WindowLayout::new(true, Pos2::new(16.0, 640.0), Vec2::new(700.0, 120.0)),
        ),
    ]
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 780.0])
            .with_title("egui Debug Kit"),
        ..Default::default()
    };
    eframe::run_native(
        "egui Debug Kit",
        options,
        Box::new(|cc| {
            let _font = install_cjk_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx);
            Ok(Box::new(DemoApp::new()))
        }),
    )
}

struct DemoApp {
    store: LayoutStore,
    scrub: f32,
    scrub_clamped: f32,
    size_w: f32,
    size_h: f32,
    size_locked: bool,
    search: String,
    flag_a: bool,
    flag_b: bool,
    position: Vec3,
    rotation: Vec3,
    scale: Vec3,
    albedo: egui::Color32,
    metallic: f32,
    roughness: f32,
    cast_shadows: bool,
    receive_shadows: bool,
    enabled: bool,
    object_name: String,
    fps: f32,
    draw_calls: u32,
    console_lines: Vec<String>,
    // New widget pack state
    gallery_tab: usize,
    text_input: String,
    text_disabled: String,
    notes: String,
    combo_idx: usize,
    combo_many_idx: usize,
    slider_val: f32,
    check_a: bool,
    check_b: bool,
    radio_idx: usize,
    tree_root_open: bool,
    tree_child_open: bool,
    // Dialogs
    dlg_confirm: bool,
    dlg_alert: bool,
    dlg_danger: bool,
    dlg_prompt: bool,
    prompt_text: String,
    dialog_last: String,
    // Pack: context / tooltip / progress / stepper / hotkey
    ctx_last: String,
    progress: f32,
    step_f: f32,
    step_i: i32,
}

impl DemoApp {
    fn new() -> Self {
        let mut store = LayoutStore::load_or_default();
        for (id, layout) in default_window_layouts() {
            store.ensure(id, layout);
        }

        Self {
            store,
            scrub: 1.25,
            scrub_clamped: 0.65,
            size_w: 1920.0,
            size_h: 1080.0,
            size_locked: true,
            search: String::new(),
            flag_a: true,
            flag_b: false,
            position: Vec3::new(1.0, 2.0, -3.5),
            rotation: Vec3::new(0.0, 45.0, 0.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
            albedo: egui::Color32::from_rgb(0x4f, 0xc1, 0xff),
            metallic: 0.2,
            roughness: 0.45,
            cast_shadows: true,
            receive_shadows: true,
            enabled: true,
            object_name: "PlayerCapsule".into(),
            fps: 144.0,
            draw_calls: 312,
            console_lines: vec![
                "[info] egui_debug_kit demo started".into(),
                format!(
                    "[info] layout file: {}",
                    LayoutStore::default_path().display()
                ),
                "[info] demo binds ` / F1 to ui_visible (engines: bind your own keys)".into(),
                "[warn] sample warning line".into(),
            ],
            gallery_tab: 0,
            text_input: "可编辑文本".into(),
            text_disabled: "禁用态（变灰）".into(),
            notes: "多行日志 / 备注…\n第二行".into(),
            combo_idx: 1,
            combo_many_idx: 0,
            slider_val: 0.4,
            check_a: true,
            check_b: false,
            radio_idx: 0,
            tree_root_open: true,
            tree_child_open: false,
            dlg_confirm: false,
            dlg_alert: false,
            dlg_danger: false,
            dlg_prompt: false,
            prompt_text: "新名称".into(),
            dialog_last: "（无）".into(),
            ctx_last: "（无）".into(),
            progress: 0.35,
            step_f: 1.0,
            step_i: 4,
        }
    }

    /// Snapshot layout fields so we can show the window without holding a store borrow.
    fn layout_snapshot(&self, id: &str) -> (bool, Pos2, Vec2, bool, bool) {
        let w = self.store.layout.windows.get(id).unwrap();
        (
            w.open,
            w.pos2(),
            w.size2(),
            w.collapsed,
            self.store.needs_seed(id),
        )
    }

    fn write_open(&mut self, id: &str, open: bool) {
        if let Some(w) = self.store.layout.windows.get_mut(id) {
            if w.open != open {
                w.open = open;
                self.store.mark_dirty();
            }
        }
    }

    fn write_collapsed(&mut self, id: &str, collapsed: bool) {
        if let Some(w) = self.store.layout.windows.get_mut(id) {
            if w.collapsed != collapsed {
                w.collapsed = collapsed;
                self.store.mark_dirty();
            }
        }
    }
}

impl eframe::App for DemoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Theme applied once at startup (see main).

        // Demo-only example binding — engines should register whatever keys they want
        // and flip `store.layout.ui_visible` themselves. The kit does not own hotkeys.
        let toggle = ui.ctx().input(|i| {
            i.key_pressed(egui::Key::Backtick) || i.key_pressed(egui::Key::F1)
        });
        if toggle {
            self.store.layout.ui_visible = !self.store.layout.ui_visible;
            self.store.mark_dirty();
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui_debug_kit::default_theme().bg_app))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if self.store.layout.ui_visible {
                        label_muted(
                            ui,
                            "拖拽 · 折叠 · 改大小 · 布局持久化  |  ` / F1 隐藏全部",
                        );
                    } else {
                        label_muted(ui, "Debug UI 已隐藏 — 按 ` 或 F1 显示");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.store.layout.ui_visible {
                            let mut dirty = false;
                            for (id, label) in [
                                (ID_CONSOLE, "Console"),
                                (ID_STATS, "Stats"),
                                (ID_INSPECTOR, "Inspector"),
                                (ID_GALLERY, "Gallery"),
                            ] {
                                if let Some(w) = self.store.layout.windows.get_mut(id) {
                                    if ui.checkbox(&mut w.open, label).changed() {
                                        dirty = true;
                                    }
                                }
                            }
                            if dirty {
                                self.store.mark_dirty();
                            }
                        }
                    });
                });
            });

        if self.store.layout.ui_visible {
            self.gallery_window(ui);
            self.inspector_window(ui);
            self.stats_window(ui);
            self.console_window(ui);
        }

        self.poll_dialogs(ui.ctx());
        show_toasts(ui.ctx());

        self.store.save_if_needed(false);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.store.save_now();
    }
}

impl DemoApp {
    fn gallery_window(&mut self, ui: &mut egui::Ui) {
        let (mut open, pos, size, mut collapsed, needs_seed) = self.layout_snapshot(ID_GALLERY);
        self.store.seed_into_egui(ui.ctx(), ID_GALLERY);

        show_debug_window(
            ui.ctx(),
            "Widget Gallery",
            self.store.window_id(ID_GALLERY),
            &mut open,
            &mut collapsed,
            pos,
            size,
            needs_seed,
            |ui| {
                tabs(
                    ui,
                    &["基础", "输入", "选择", "其它"],
                    &mut self.gallery_tab,
                );
                ui.add_space(4.0);

                egui::ScrollArea::vertical().show(ui, |ui| match self.gallery_tab {
                    0 => self.gallery_tab_basic(ui),
                    1 => self.gallery_tab_input(ui),
                    2 => self.gallery_tab_choice(ui),
                    _ => self.gallery_tab_misc(ui),
                });
            },
        );

        if needs_seed {
            self.store.clear_seed(ID_GALLERY);
        }
        self.write_open(ID_GALLERY, open);
        self.write_collapsed(ID_GALLERY, collapsed);
        self.store.harvest(ui.ctx(), ID_GALLERY);
    }

    fn gallery_tab_basic(&mut self, ui: &mut egui::Ui) {
        foldout_section(ui, "按钮（启用 / 禁用）", true, |ui| {
            label_muted(ui, "悬停变亮 · 按下变暗内陷 · 禁用变灰不可点");
            ui.horizontal_wrapped(|ui| {
                let _ = primary_button(ui, "Primary", true);
                let _ = secondary_button(ui, "Secondary", true);
                let _ = ghost_button(ui, "Ghost", true);
                let _ = danger_button(ui, "Danger", true);
            });
            ui.horizontal_wrapped(|ui| {
                let _ = primary_button(ui, "Primary", false);
                let _ = secondary_button(ui, "Secondary", false);
                let _ = ghost_button(ui, "Ghost", false);
                let _ = danger_button(ui, "Danger", false);
            });
        });

        foldout_section(ui, "工具条 toolbar", true, |ui| {
            toolbar(ui, |ui| {
                let _ = secondary_button(ui, "刷新", true);
                let _ = secondary_button(ui, "保存", true);
                ui.add_space(8.0);
                let _ = ghost_button(ui, "更多", true);
            });
        });

        foldout_section(ui, "Scrub 数字", true, |ui| {
            field_row(ui, "Free", |ui| {
                drag_f32(
                    ui,
                    &mut self.scrub,
                    DragF32Options {
                        speed: 0.1,
                        decimals: Some(3),
                        show_bar: false,
                        suffix: Some(""),
                        ..Default::default()
                    },
                );
            });
            field_row(ui, "0…1 bar", |ui| {
                drag_f32(
                    ui,
                    &mut self.scrub_clamped,
                    DragF32Options {
                        speed: 0.005,
                        min: 0.0,
                        max: 1.0,
                        decimals: Some(3),
                        show_bar: true,
                        ..Default::default()
                    },
                );
            });
            label_muted(ui, "拖 ↔ · Shift=精细 · Alt=粗调");
        });

        foldout_section(ui, "Vector3 / Size / Color", true, |ui| {
            field_row(ui, "Position", |ui| {
                vec3_field(ui, &mut self.position, 0.1);
            });
            field_row(ui, "Size", |ui| {
                size_field(ui, &mut self.size_w, &mut self.size_h, &mut self.size_locked);
            });
            field_row(ui, "Albedo", |ui| {
                color_edit(ui, &mut self.albedo);
            });
        });
    }

    fn gallery_tab_input(&mut self, ui: &mut egui::Ui) {
        foldout_section(ui, "文本框（启用 / 禁用）", true, |ui| {
            field_row(ui, "启用", |ui| {
                text_field(ui, &mut self.text_input, true);
            });
            field_row(ui, "禁用", |ui| {
                text_field(ui, &mut self.text_disabled, false);
            });
        });

        foldout_section(ui, "多行文本", true, |ui| {
            multiline(ui, &mut self.notes, 4, true);
            ui.add_space(4.0);
            label_muted(ui, "下方为禁用多行：");
            let mut disabled_notes = self.notes.clone();
            multiline(ui, &mut disabled_notes, 2, false);
        });

        foldout_section(ui, "滑条 slider_f32", true, |ui| {
            field_row(ui, "启用", |ui| {
                slider_f32(ui, &mut self.slider_val, 0.0..=1.0, true);
            });
            let mut disabled_val = self.slider_val;
            field_row(ui, "禁用", |ui| {
                slider_f32(ui, &mut disabled_val, 0.0..=1.0, false);
            });
        });

        foldout_section(ui, "搜索", true, |ui| {
            search_field(ui, &mut self.search);
        });
    }

    fn gallery_tab_choice(&mut self, ui: &mut egui::Ui) {
        foldout_section(ui, "下拉 combo", true, |ui| {
            field_row(ui, "模式", |ui| {
                combo(
                    ui,
                    "gallery_combo",
                    &mut self.combo_idx,
                    &["Wireframe", "Shaded", "Normals", "Depth"],
                    true,
                );
            });
            let mut disabled_idx = self.combo_idx;
            field_row(ui, "禁用", |ui| {
                combo(
                    ui,
                    "gallery_combo_off",
                    &mut disabled_idx,
                    &["Wireframe", "Shaded", "Normals", "Depth"],
                    false,
                );
            });
            // > MAX_PLAIN options → filter + scroll in popup
            const MANY: &[&str] = &[
                "Ambient Occlusion",
                "Bloom",
                "Chromatic Aberration",
                "Depth of Field",
                "Exposure",
                "Fog",
                "Motion Blur",
                "SSR",
                "SSAO",
                "TAA",
                "Tone Mapping",
                "Vignette",
                "Volumetric Light",
            ];
            field_row(ui, "多项(>8)", |ui| {
                combo(
                    ui,
                    "gallery_combo_many",
                    &mut self.combo_many_idx,
                    MANY,
                    true,
                );
            });
        });

        foldout_section(ui, "复选 / 单选", true, |ui| {
            checkbox_row(ui, "Cast Shadows", &mut self.check_a, true);
            checkbox_row(ui, "Receive Shadows", &mut self.check_b, true);
            let mut locked = true;
            checkbox_row(ui, "锁定（禁用）", &mut locked, false);
            separator(ui);
            for (i, label) in ["Low", "Medium", "High"].iter().enumerate() {
                if radio_row(ui, label, self.radio_idx == i, true).clicked() {
                    self.radio_idx = i;
                }
            }
            let _ = radio_row(ui, "Ultra（禁用）", false, false);
        });

        foldout_section(ui, "开关 / 状态", true, |ui| {
            toggle_row(ui, "Enable debug overlay", &mut self.flag_a);
            toggle_row(ui, "Show colliders", &mut self.flag_b);
            ui.horizontal(|ui| {
                status_chip(ui, StatusKind::Ready);
                status_chip(ui, StatusKind::Warn);
                status_chip(ui, StatusKind::Error);
            });
        });
    }

    fn gallery_tab_misc(&mut self, ui: &mut egui::Ui) {
        foldout_section(ui, "树 tree_node", true, |ui| {
            tree_node(ui, "root", "Scene", &mut self.tree_root_open, |ui| {
                tree_node(ui, "child", "Player", &mut self.tree_child_open, |ui| {
                    label_muted(ui, "CapsuleCollider");
                    label_muted(ui, "MeshRenderer");
                });
                label_muted(ui, "DirectionalLight");
            });
        });

        foldout_section(ui, "分隔线", true, |ui| {
            label_muted(ui, "上方");
            separator(ui);
            label_muted(ui, "下方");
        });

        foldout_section(ui, "对话框", true, |ui| {
            label_muted(ui, "模态：半透明遮罩 · Esc / 点遮罩关闭");
            ui.horizontal_wrapped(|ui| {
                if secondary_button(ui, "确认", true).clicked() {
                    self.dlg_confirm = true;
                }
                if secondary_button(ui, "提示", true).clicked() {
                    self.dlg_alert = true;
                }
                if danger_button(ui, "危险确认", true).clicked() {
                    self.dlg_danger = true;
                }
                if secondary_button(ui, "输入", true).clicked() {
                    self.dlg_prompt = true;
                }
            });
            ui.add_space(4.0);
            label_muted(ui, &format!("上次：{}", self.dialog_last));
        });

        foldout_section(ui, "Toast", true, |ui| {
            label_muted(ui, "右下角 · 约 2.5s 自动消失 · 点击可提前关闭");
            ui.horizontal_wrapped(|ui| {
                if secondary_button(ui, "代码已重新加载", true).clicked() {
                    toast(ui.ctx(), "代码已重新加载");
                }
                if secondary_button(ui, "成功", true).clicked() {
                    toast_success(ui.ctx(), "保存成功");
                }
                if danger_button(ui, "错误", true).clicked() {
                    toast_error(ui.ctx(), "加载失败：找不到资源");
                }
            });
        });

        foldout_section(ui, "右键菜单 / Tooltip", true, |ui| {
            label_muted(ui, "右键目标区域打开菜单 · 悬停看 Tooltip");
            let target = secondary_button(ui, "右键我 / 悬停我", true);
            let target = tooltip(target, "短说明：保存当前调试布局");
            context_menu(&target, |ui| {
                menu_label(ui, "操作");
                if menu_item(ui, "复制").clicked() {
                    self.ctx_last = "复制".into();
                }
                if menu_item(ui, "粘贴").clicked() {
                    self.ctx_last = "粘贴".into();
                }
                menu_separator(ui);
                if menu_item(ui, "重命名").clicked() {
                    self.ctx_last = "重命名".into();
                }
                let _ = menu_item_enabled(ui, "锁定（禁用）", false);
                menu_separator(ui);
                if menu_item(ui, "删除").clicked() {
                    self.ctx_last = "删除".into();
                }
            });
            ui.add_space(4.0);
            label_muted(ui, &format!("菜单上次：{}", self.ctx_last));
        });

        foldout_section(ui, "进度 / 转圈", true, |ui| {
            field_row(ui, "进度", |ui| {
                progress_bar(ui, self.progress);
            });
            field_row(ui, "调节", |ui| {
                slider_f32(ui, &mut self.progress, 0.0..=1.0, true);
            });
            ui.horizontal(|ui| {
                spinner(ui);
                ui.add_space(8.0);
                spinner_with_label(ui, "加载中…");
            });
        });

        foldout_section(ui, "步进器 stepper", true, |ui| {
            field_row(ui, "f32", |ui| {
                stepper_f32(ui, &mut self.step_f, 0.1, 0.0..=10.0, true);
            });
            field_row(ui, "i32", |ui| {
                stepper_i32(ui, &mut self.step_i, 1, 0..=16, true);
            });
            let mut off_f = self.step_f;
            field_row(ui, "禁用", |ui| {
                stepper_f32(ui, &mut off_f, 0.1, 0.0..=10.0, false);
            });
        });

        foldout_section(ui, "快捷键条", true, |ui| {
            hotkey_bar(
                ui,
                &[
                    ("`", "显隐面板"),
                    ("F1", "显隐面板"),
                    ("Ctrl+S", "保存布局"),
                    ("Esc", "关闭对话框"),
                ],
            );
        });
    }

    fn inspector_window(&mut self, ui: &mut egui::Ui) {
        let (mut open, pos, size, mut collapsed, needs_seed) = self.layout_snapshot(ID_INSPECTOR);
        self.store.seed_into_egui(ui.ctx(), ID_INSPECTOR);

        show_debug_window(
            ui.ctx(),
            "Inspector",
            self.store.window_id(ID_INSPECTOR),
            &mut open,
            &mut collapsed,
            pos,
            size,
            needs_seed,
            |ui| {
                ui.horizontal(|ui| {
                    accent_label(ui, "MeshRenderer");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.enabled {
                            status_chip(ui, StatusKind::Ready);
                        } else {
                            status_chip(ui, StatusKind::Warn);
                        }
                    });
                });

                field_row(ui, "Name", |ui| {
                    text_field(ui, &mut self.object_name, true);
                });
                toggle_row(ui, "Enabled", &mut self.enabled);

                foldout_section(ui, "Transform", true, |ui| {
                    field_row(ui, "Position", |ui| {
                        vec3_field(ui, &mut self.position, 0.05);
                    });
                    field_row(ui, "Rotation", |ui| {
                        vec3_field(ui, &mut self.rotation, 0.5);
                    });
                    field_row(ui, "Scale", |ui| {
                        vec3_field(ui, &mut self.scale, 0.01);
                    });
                });

                foldout_section(ui, "Material", true, |ui| {
                    field_row(ui, "Albedo", |ui| {
                        color_edit(ui, &mut self.albedo);
                    });
                    field_row(ui, "Metallic", |ui| {
                        drag_f32(
                            ui,
                            &mut self.metallic,
                            DragF32Options {
                                speed: 0.01,
                                min: 0.0,
                                max: 1.0,
                                decimals: Some(3),
                                ..Default::default()
                            },
                        );
                    });
                    field_row(ui, "Roughness", |ui| {
                        drag_f32(
                            ui,
                            &mut self.roughness,
                            DragF32Options {
                                speed: 0.01,
                                min: 0.0,
                                max: 1.0,
                                decimals: Some(3),
                                ..Default::default()
                            },
                        );
                    });
                });

                foldout_section(ui, "Lighting", false, |ui| {
                    toggle_row(ui, "Cast Shadows", &mut self.cast_shadows);
                    toggle_row(ui, "Receive Shadows", &mut self.receive_shadows);
                });

                ui.horizontal(|ui| {
                    let _ = primary_button(ui, "Apply", true);
                    if secondary_button(ui, "Reset", true).clicked() {
                        self.scrub = 1.25;
                        self.search.clear();
                        self.flag_a = true;
                        self.flag_b = false;
                        self.position = Vec3::new(1.0, 2.0, -3.5);
                        self.rotation = Vec3::new(0.0, 45.0, 0.0);
                        self.scale = Vec3::new(1.0, 1.0, 1.0);
                        self.albedo = egui::Color32::from_rgb(0x4f, 0xc1, 0xff);
                        self.metallic = 0.2;
                        self.roughness = 0.45;
                        self.cast_shadows = true;
                        self.receive_shadows = true;
                        self.enabled = true;
                        self.object_name = "PlayerCapsule".into();
                    }
                    if danger_button(ui, "Delete", self.enabled).clicked() {
                        self.enabled = false;
                    }
                    let _ = ghost_button(ui, "Ping", true);
                });
            },
        );

        if needs_seed {
            self.store.clear_seed(ID_INSPECTOR);
        }
        self.write_open(ID_INSPECTOR, open);
        self.write_collapsed(ID_INSPECTOR, collapsed);
        self.store.harvest(ui.ctx(), ID_INSPECTOR);
    }

    fn stats_window(&mut self, ui: &mut egui::Ui) {
        let (mut open, pos, size, mut collapsed, needs_seed) = self.layout_snapshot(ID_STATS);
        self.store.seed_into_egui(ui.ctx(), ID_STATS);

        show_debug_window(
            ui.ctx(),
            "Stats",
            self.store.window_id(ID_STATS),
            &mut open,
            &mut collapsed,
            pos,
            size,
            needs_seed,
            |ui| {
                field_row(ui, "FPS", |ui| {
                    drag_f32(
                        ui,
                        &mut self.fps,
                        DragF32Options {
                            speed: 1.0,
                            min: 1.0,
                            max: 1000.0,
                            decimals: Some(1),
                            ..Default::default()
                        },
                    );
                });
                ui.horizontal(|ui| {
                    label_muted(ui, "Draw calls");
                    ui.label(format!("{}", self.draw_calls));
                });
                status_chip(ui, StatusKind::Ready);
                label_muted(ui, "Sample perf overlay");
            },
        );

        if needs_seed {
            self.store.clear_seed(ID_STATS);
        }
        self.write_open(ID_STATS, open);
        self.write_collapsed(ID_STATS, collapsed);
        self.store.harvest(ui.ctx(), ID_STATS);
    }

    fn console_window(&mut self, ui: &mut egui::Ui) {
        let (mut open, pos, size, mut collapsed, needs_seed) = self.layout_snapshot(ID_CONSOLE);
        self.store.seed_into_egui(ui.ctx(), ID_CONSOLE);

        show_debug_window(
            ui.ctx(),
            "Console",
            self.store.window_id(ID_CONSOLE),
            &mut open,
            &mut collapsed,
            pos,
            size,
            needs_seed,
            |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &self.console_lines {
                            if line.contains("[warn]") {
                                ui.colored_label(egui_debug_kit::default_theme().text_warn, line);
                            } else {
                                ui.monospace(line);
                            }
                        }
                    });
            },
        );

        if needs_seed {
            self.store.clear_seed(ID_CONSOLE);
        }
        self.write_open(ID_CONSOLE, open);
        self.write_collapsed(ID_CONSOLE, collapsed);
        self.store.harvest(ui.ctx(), ID_CONSOLE);
    }

    fn poll_dialogs(&mut self, ctx: &egui::Context) {
        // Snapshot open flags so we can report cancel when the dialog closes without OK.
        let c_open = self.dlg_confirm;
        let a_open = self.dlg_alert;
        let d_open = self.dlg_danger;
        let p_open = self.dlg_prompt;

        if confirm(
            ctx,
            &mut self.dlg_confirm,
            "确认操作",
            "确定要应用当前更改吗？",
        ) {
            self.dialog_last = "确认".into();
        } else if c_open && !self.dlg_confirm {
            self.dialog_last = "取消".into();
        }

        if alert(
            ctx,
            &mut self.dlg_alert,
            "提示",
            "布局已保存到本地。",
        ) {
            self.dialog_last = "提示：确定".into();
        } else if a_open && !self.dlg_alert {
            self.dialog_last = "提示：关闭".into();
        }

        if danger_confirm(
            ctx,
            &mut self.dlg_danger,
            "删除对象",
            "此操作不可撤销，确定删除吗？",
        ) {
            self.dialog_last = "危险确认：删除".into();
        } else if d_open && !self.dlg_danger {
            self.dialog_last = "危险确认：取消".into();
        }

        if prompt(
            ctx,
            &mut self.dlg_prompt,
            "重命名",
            "请输入新的对象名称：",
            &mut self.prompt_text,
        ) {
            self.dialog_last = format!("输入：{}", self.prompt_text);
        } else if p_open && !self.dlg_prompt {
            self.dialog_last = "输入：取消".into();
        }
    }
}

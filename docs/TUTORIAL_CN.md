# egui_debug_kit 教程

> English: [TUTORIAL.md](TUTORIAL.md) · 项目说明：[../README_CN.md](../README_CN.md)

把本库接到游戏引擎或工具里的完整指南，覆盖主要控件的可复制 Rust 片段。

---

## 目录

1. [安装依赖](#1-安装依赖)
2. [主题与中文字体](#2-主题与中文字体)
3. [浮动 Debug 窗](#3-浮动-debug-窗)
4. [全局显隐](#4-全局显隐)
5. [最小引擎帧循环](#5-最小引擎帧循环)
6. [控件](#6-控件)
7. [常见坑](#7-常见坑)
8. [可运行示例](#8-可运行示例)

---

## 1. 安装依赖

### Path 依赖（引擎已有 egui）

关闭默认 `demo` feature，避免拉进 `eframe`：

```toml
[dependencies]
egui = "0.36"  # 必须与本 crate 对齐
egui_debug_kit = { path = "../egui-debug-kit", default-features = false }
```

### 本地 demo / 画廊

```bash
cargo run --bin demo
cargo run --example minimal_panel --features demo
```

库本体只依赖 **egui + serde**。`eframe`（glow）在可选 feature `demo` 后面。

---

## 2. 主题与中文字体

启动时调用一次（或每帧调用也可以，调试用途足够幂等）：

```rust
use egui_debug_kit::{apply_theme, apply_theme_with, default_theme, install_cjk_fonts};

fn setup(ctx: &egui::Context) {
    let _loaded = install_cjk_fonts(ctx); // Option<PathBuf> — 找不到中文字体则为 None
    apply_theme(ctx);

    // 或自定义：
    // let mut t = default_theme();
    // t.accent = egui::Color32::from_rgb(0x4f, 0xc1, 0xff);
    // apply_theme_with(ctx, &t);
}
```

`EditorTheme` 是 `DebugTheme` 的类型别名。

---

## 3. 浮动 Debug 窗

### 类型

- `WindowLayout` — 单窗 `open` / `collapsed` / `pos` / `size`
- `DebugUiLayout` — `ui_visible` + 窗口表
- `LayoutStore` — JSON 读写，以及 egui Area 的 seed/harvest

默认 JSON：`<exe_dir>/egui_debug_kit_layout.json`，否则当前工作目录。

### 真实的 `show_debug_window` API

```rust
pub fn show_debug_window(
    ctx: &egui::Context,
    title: &str,
    id: egui::Id,
    open: &mut bool,
    collapsed: &mut bool,
    pos: egui::Pos2,
    size: egui::Vec2,
    needs_seed: bool,
    add_body: impl FnOnce(&mut egui::Ui),
);
```

每帧典型写法（与 demo 一致）：

```rust
use egui::{Pos2, Vec2};
use egui_debug_kit::{show_debug_window, LayoutStore, WindowLayout};

const ID: &str = "my_game/inspector";

fn draw_inspector(ctx: &egui::Context, store: &mut LayoutStore) {
    store.ensure(
        ID,
        WindowLayout::new(true, Pos2::new(16.0, 36.0), Vec2::new(320.0, 480.0)),
    );

    let (mut open, pos, size, mut collapsed, needs_seed) = {
        let w = store.layout.windows.get(ID).unwrap();
        (w.open, w.pos2(), w.size2(), w.collapsed, store.needs_seed(ID))
    };
    store.seed_into_egui(ctx, ID);

    show_debug_window(
        ctx,
        "Inspector",
        store.window_id(ID),
        &mut open,
        &mut collapsed,
        pos,
        size,
        needs_seed,
        |ui| {
            ui.label("Hello debug");
        },
    );

    if needs_seed {
        store.clear_seed(ID);
    }
    let mut dirty = false;
    if let Some(w) = store.layout.windows.get_mut(ID) {
        if w.open != open {
            w.open = open;
            dirty = true;
        }
        if w.collapsed != collapsed {
            w.collapsed = collapsed;
            dirty = true;
        }
    }
    if dirty {
        store.mark_dirty();
    }
    store.harvest(ctx, ID);
}
```

`LayoutStore::reset_windows` 可恢复默认几何并刷新 Area id，让布局重新 seed。

---

## 4. 全局显隐

库只提供 `DebugUiLayout::ui_visible` 总开关（会持久化），**不注册快捷键**。引擎自行绑键/菜单并翻转该标志。demo 里用 `` ` `` / F1 仅作示例。

```rust
// 宿主自行绑定（示例键；请换成你的）
let toggle = ctx.input(|i| {
    i.key_pressed(egui::Key::Backtick) || i.key_pressed(egui::Key::F1)
});
if toggle {
    store.layout.ui_visible = !store.layout.ui_visible;
    store.mark_dirty();
}
if !store.layout.ui_visible {
    // 跳过绘制各窗；仍可 show_toasts / save
}
```

---

## 5. 最小引擎帧循环

只要 egui `Context`——引擎里 **不需要 eframe**：

```rust
use egui_debug_kit::{apply_theme, show_toasts, LayoutStore};

struct DebugUi {
    store: LayoutStore,
}

impl DebugUi {
    fn new() -> Self {
        Self {
            store: LayoutStore::load_or_default(),
        }
    }

    /// 创建 egui Context 后调用一次。
    fn setup(ctx: &egui::Context) {
        let _ = egui_debug_kit::install_cjk_fonts(ctx);
        apply_theme(ctx);
    }

    /// 每帧在 egui begin 之后 / end 之前调用。
    fn frame(&mut self, ctx: &egui::Context) {
        apply_theme(ctx);
        // 引擎自行绑键，翻转 ui_visible
        let toggle = ctx.input(|i| {
            i.key_pressed(egui::Key::Backtick) || i.key_pressed(egui::Key::F1)
        });
        if toggle {
            self.store.layout.ui_visible = !self.store.layout.ui_visible;
            self.store.mark_dirty();
        }
        if self.store.layout.ui_visible {
            // draw_inspector(ctx, &mut self.store);
        }
        show_toasts(ctx);
        self.store.save_if_needed(false);
    }

    fn shutdown(&mut self) {
        self.store.save_now();
    }
}
```

带窗口的冒烟测试见 [`examples/minimal_panel.rs`](../examples/minimal_panel.rs)。

---

## 6. 控件

除非另说，假定有 `ui: &mut egui::Ui` 与 `ctx: &egui::Context`。从 `egui_debug_kit::*` 导入。

### 按钮

```rust
if primary_button(ui, "Apply", true).clicked() { /* ... */ }
if secondary_button(ui, "Cancel", true).clicked() { /* ... */ }
let _ = ghost_button(ui, "Ghost", true);
let _ = danger_button(ui, "Delete", true);
let _ = primary_button(ui, "Disabled", false); // 变暗
```

### 页签

```rust
let mut tab = 0usize;
tabs(ui, &["基础", "输入", "其它"], &mut tab);
match tab {
    0 => { /* 基础 */ }
    1 => { /* 输入 */ }
    _ => { /* 其它 */ }
}
```

### 文本 / 搜索

```rust
let mut name = String::from("Player");
let mut notes = String::from("第一行\n第二行");
let mut query = String::new();

text_field(ui, &mut name, true);
text_field(ui, &mut name, false); // 禁用（变暗）
multiline(ui, &mut notes, 3, true);
search_field(ui, &mut query);
```

### 下拉（纯列表 vs 过滤）

- ≤ `MAX_PLAIN`（8）：纯列表
- > 8：过滤框 + 滚动
- 弹层宽度对齐入口；悬停用内侧描边

```rust
let mut idx = 0usize;
let few = ["A", "B", "C"];
combo(ui, "combo_few", &mut idx, &few, true);

let mut many_idx = 0usize;
let options: Vec<String> = (0..20).map(|i| format!("Item {i}")).collect();
let refs: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
combo(ui, "combo_owned", &mut many_idx, &refs, true);
```

### 滑条

```rust
let mut t = 0.5_f32;
slider_f32(ui, &mut t, 0.0..=1.0, true);
```

### 数字拖拽 `f32`（scrub）

```rust
let mut metal = 0.2_f32;
drag_f32(ui, &mut metal, DragF32Options {
    speed: 0.01,
    min: 0.0,
    max: 1.0,
    decimals: Some(3),
    show_bar: true,
    ..Default::default()
});
// Shift = 精细，Alt = 粗调（×10）
```

### Vector3 / 尺寸 / 颜色

```rust
let mut pos = Vec3::new(1.0, 2.0, -3.0);
vec3_field(ui, &mut pos, 0.1);

let mut w = 1920.0_f32;
let mut h = 1080.0_f32;
let mut locked = true;
size_field(ui, &mut w, &mut h, &mut locked);

let mut color = egui::Color32::from_rgb(0x4f, 0xc1, 0xff);
color_edit(ui, &mut color);
```

### 开关 / 复选 / 单选

```rust
let mut on = true;
toggle_row(ui, "投射阴影", &mut on);

let mut a = true;
let mut b = false;
checkbox_row(ui, "标志 A", &mut a, true);
checkbox_row(ui, "标志 B", &mut b, true);

let mut radio = 0usize;
if radio_row(ui, "模式 A", radio == 0, true).clicked() { radio = 0; }
if radio_row(ui, "模式 B", radio == 1, true).clicked() { radio = 1; }
```

### 树 / 工具条 / 分隔线 / 标签

```rust
let mut root_open = true;
let mut child_open = false;
tree_node(ui, "tree_root", "Root", &mut root_open, |ui| {
    tree_node(ui, "tree_child", "Child", &mut child_open, |ui| {
        ui.label("leaf");
    });
});

toolbar(ui, |ui| {
    let _ = primary_button(ui, "Play", true);
    let _ = secondary_button(ui, "Pause", true);
});

separator(ui);
label_muted(ui, "提示文字");
accent_label(ui, "强调");
```

### 字段行 / 折叠段

```rust
foldout_section(ui, "Transform", true, |ui| {
    field_row(ui, "Position", |ui| {
        let mut p = Vec3::default();
        vec3_field(ui, &mut p, 0.1);
    });
});
```

### 对话框（模态）

用 `bool` 开关；打开时每帧调用。确定那一帧返回 `true`。

```rust
let mut dlg_confirm = false;
let mut dlg_alert = false;
let mut dlg_danger = false;
let mut dlg_prompt = false;
let mut prompt_text = String::from("新名称");

if primary_button(ui, "确认…", true).clicked() { dlg_confirm = true; }
if primary_button(ui, "提示…", true).clicked() { dlg_alert = true; }
if danger_button(ui, "危险…", true).clicked() { dlg_danger = true; }
if primary_button(ui, "输入…", true).clicked() { dlg_prompt = true; }

if confirm(ctx, &mut dlg_confirm, "确认", "应用更改？") {
    // 确定
}
if alert(ctx, &mut dlg_alert, "提示", "完成。") {
    // 点确定关闭
}
if danger_confirm(ctx, &mut dlg_danger, "删除？", "此操作不可撤销。") {
    // 确定（危险按钮）
}
if prompt(ctx, &mut dlg_prompt, "重命名", "输入名称：", &mut prompt_text) {
    // 确定 — prompt_text 为输入值
}
```

点遮罩 / Esc 关闭且不返回 `true`。基于 `egui::Modal`。

### Toast

随时 `push`；**必须**每帧调用 `show_toasts(ctx)`：

```rust
if primary_button(ui, "Reload", true).clicked() {
    toast_success(ctx, "代码已重新加载");
    // toast(ctx, "普通");
    // toast_error(ctx, "失败");
    // toast_kind(ctx, ToastKind::Info, "…");
}
show_toasts(ctx); // 右下角叠放，约 2.5s 淡出，可点击关掉
```

### 右键菜单 / Tooltip

```rust
let resp = ui.label("右键我");
context_menu(&resp, |ui| {
    menu_label(ui, "操作");
    menu_separator(ui);
    if menu_item(ui, "复制").clicked() { /* ... */ }
    if menu_item_enabled(ui, "粘贴", false).clicked() { /* 禁用 */ }
});

let r = primary_button(ui, "悬停", true);
tooltip(r, "简短说明");
```

### 进度 / 转圈 / 步进器 / 快捷键条

```rust
progress_bar(ui, 0.35);
progress_bar_ex(ui, 0.8, false);
spinner(ui);
spinner_with_label(ui, "加载中…");

let mut step_f = 1.0_f32;
let mut step_i = 4_i32;
stepper_f32(ui, &mut step_f, 0.5, 0.0..=10.0, true);
stepper_i32(ui, &mut step_i, 1, 0..=16, true);

hotkey_bar(ui, &[
    ("Ctrl+S", "保存"),
    ("`", "显隐 UI"),
    ("F1", "显隐 UI"),
]);
```

### 状态芯片

```rust
status_chip(ui, StatusKind::Ready);
status_chip(ui, StatusKind::Warn);
status_chip(ui, StatusKind::Error);
```

---

## 7. 常见坑

| 问题 | 处理 |
|------|------|
| 下拉弹层比入口宽很多 | 本库已对齐入口宽度 + 内侧描边；请用最新代码 |
| 悬停描边撑大布局 | 本库用 **Inside** 描边；自定义 chrome 勿用会 expansion 的画法 |
| 对话框挡不住后面 | 用库的 `confirm` / `alert` / …（模态）；`open` 为真时每帧调用 |
| Toast 不出现 | 本帧忘了 `show_toasts(ctx)` |
| Toast 立刻没了 | 队列在 `Context` temp data——push 后每帧都要 `show_toasts` |
| 折叠后窗口尺寸乱跳 | show 后务必 `harvest`；不要把折叠条高度当成完整高度写入（库已处理） |
| 布局不恢复 | 需要 `ensure` + `seed_into_egui` + seed 后 `clear_seed`；id 用 `store.window_id(id)` |
| 中文方块字 | 首帧绘制前调用 `install_cjk_fonts`；系统需有 CJK 字体 |
| 引擎被拉进 eframe | 使用 `default-features = false` |

---

## 8. 可运行示例

| 路径 | 内容 |
|------|------|
| [`examples/minimal_panel.rs`](../examples/minimal_panel.rs) | 小型 eframe（glow）：主题、一窗、toast、热键 |
| [`docs/examples/`](examples/) | 参考片段（不是 Cargo target） |
| `cargo run --bin demo` | 完整画廊 |

```bash
cargo run --example minimal_panel --features demo
cargo build --bin demo
```

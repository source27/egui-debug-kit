# egui_debug_kit

> English: [README.md](README.md)

游戏内 / 开发调试用的 **egui 深色组件库**与浮动窗辅助工具。

![egui_debug_kit demo — Widget Gallery](docs/images/demo.png)

| | |
|---|---|
| Crate | `egui_debug_kit` **0.1.0** |
| egui | **0.36** |
| 许可 | [MIT](LICENSE) |
| MSRV | rustc ≥ **1.95** |

---

## 特性

- 直角（`radius = 0`）+ 紧凑间距的深色 Inspector 主题
- 数字拖拽（Shift 精细 / Alt 粗调）、分轴 Vector3、色块取色、开关
- 控件：按钮、页签、输入、下拉（≤8 纯列表 / >8 带搜索滚动）、滑条、树、工具条、对话框、Toast、右键菜单、Tooltip、进度/转圈、步进器、快捷键条等
- 浮动窗布局持久化（位置 / 大小 / 开关 / 折叠）
- 可选全局显隐标志 `ui_visible`（宿主自行绑键）——见 [全局显隐](#全局显隐)
- 库本体只依赖 **egui**（+ serde）；`eframe`（glow）仅用于本地 demo 二进制

---

## 环境

| 项目 | 要求 |
|------|------|
| Rust | ≥ 1.95（见 `Cargo.toml` 的 `rust-version`） |
| egui | 0.36（必须与本 crate 对齐） |
| OS | Linux / Windows / macOS（demo 用 eframe glow） |
| CJK 字体 | 可选；`install_cjk_fonts` 会尝试加载系统中文字体 |

Demo 使用 **OpenGL (glow)** 后端，避免 Windows 上 eframe 默认 wgpu 与 `windows` crate 版本冲突。

---

## 安装

引擎已有 egui 时（推荐，避免拉进 `eframe`）：

```toml
[dependencies]
egui = "0.36"  # 必须与本 crate 对齐
egui_debug_kit = { path = "../egui-debug-kit", default-features = false }
```

本地要跑画廊 / examples 时，保留默认 `demo` feature（可选 `eframe` glow）。

---

## 快速开始

```bash
cd egui-debug-kit
cargo run --bin demo
# 或
cargo run --release --bin demo
```

窗口标题：`egui Debug Kit`。浮动窗：Widget Gallery / Inspector / Stats / Console。背景为纯色 `CentralPanel`，无停靠侧栏。

最小可运行示例：

```bash
cargo run --example minimal_panel --features demo
```

---

## 文档

| 文档 | 说明 |
|------|------|
| [docs/TUTORIAL_CN.md](docs/TUTORIAL_CN.md) | 完整中文教程 + 可复制代码 |
| [docs/TUTORIAL.md](docs/TUTORIAL.md) | Full English tutorial |
| [docs/examples/](docs/examples/) | 独立参考片段 |
| [examples/minimal_panel.rs](examples/minimal_panel.rs) | 可运行的 eframe（glow）最小面板 |
| [tokens.json](tokens.json) | 设计 token |
| [interactions.md](interactions.md) | 交互说明 |

---

## 用法

### 主题 + 浮动窗

`show_debug_window` 显式接收布局字段（open / collapsed / pos / size / seed）：

```rust
use egui::{Pos2, Vec2};
use egui_debug_kit::{
    apply_theme, install_cjk_fonts, show_debug_window, show_toasts,
    LayoutStore, WindowLayout,
};

fn setup(ctx: &egui::Context) {
    let _ = install_cjk_fonts(ctx); // 可选 CJK
    apply_theme(ctx);
}

fn frame(ctx: &egui::Context, store: &mut LayoutStore) {
    // 宿主自行翻转 ui_visible（任意键 / 菜单）。库不注册快捷键。
    if !store.layout.ui_visible {
        show_toasts(ctx);
        store.save_if_needed(false);
        return;
    }

    const ID: &str = "my_game/inspector";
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
            // 在这里放 debug 控件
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

    show_toasts(ctx); // 使用 toast 时每帧调用一次
    store.save_if_needed(false);
}
```

要点：

- `apply_theme` / `apply_theme_with`：应用 `DebugTheme`（`EditorTheme` 为别名）。
- `LayoutStore`：默认写入可执行文件旁的 `egui_debug_kit_layout.json`（否则当前工作目录）。
- 使用 `toast` / `toast_success` / `toast_error` 时，每帧调用 `show_toasts(ctx)`。
- 每个控件的可复制示例见 [docs/TUTORIAL_CN.md](docs/TUTORIAL_CN.md)。

### 控件示例

```rust
use egui_debug_kit::{
    color_edit, drag_f32, field_row, foldout_section, primary_button,
    toast_success, vec3_field, DragF32Options, Vec3,
};

fn debug_ui(ctx: &egui::Context, ui: &mut egui::Ui, pos: &mut Vec3, color: &mut egui::Color32) {
    foldout_section(ui, "Transform", true, |ui| {
        field_row(ui, "Position", |ui| {
            vec3_field(ui, pos, 0.1);
        });
    });

    field_row(ui, "Albedo", |ui| {
        color_edit(ui, color);
    });

    let mut metal = 0.2_f32;
    field_row(ui, "Metallic", |ui| {
        drag_f32(ui, &mut metal, DragF32Options {
            speed: 0.01,
            min: 0.0,
            max: 1.0,
            ..Default::default()
        });
    });

    if primary_button(ui, "Reload", true).clicked() {
        toast_success(ctx, "代码已重新加载");
    }
}
```

---

## 全局显隐

库提供 `DebugUiLayout::ui_visible` 作为总开关（会写入布局 JSON），**不注册任何快捷键**。由引擎/宿主自己绑定按键、手柄或菜单，再翻转该标志：

```rust
// 示例：宿主自行绑定（demo 用 ` / F1；引擎请用自己的键）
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

隐藏时不画各窗，但保留各自的 `open` / 几何，再次显示时原样回来。

---

## 控件一览

| 控件 | API |
|------|-----|
| 主/次/幽灵/危险按钮 | `primary_button`, `secondary_button`, `ghost_button`, `danger_button` |
| 页签 | `tabs` |
| 单行 / 多行文本 | `text_field`, `multiline` |
| 搜索框 | `search_field` |
| 下拉（≤8 纯列表；>8 过滤+滚动；宽度对齐入口） | `combo`, `MAX_PLAIN` (= 8) |
| 滑条 | `slider_f32` |
| 复选 / 单选 | `checkbox_row`, `radio_row` |
| 树节点 | `tree_node` |
| 工具条 | `toolbar` |
| 分隔线 | `separator` |
| 数字拖拽（scrub） | `drag_f32`, `DragF32Options` |
| Vector3 分轴 | `vec3_field`, `Vec3` |
| 宽高 + 比例锁 | `size_field` |
| 颜色编辑 | `color_edit` |
| 开关行 | `toggle_row` |
| 状态芯片 | `status_chip`, `StatusKind` |
| 确认 / 提示 / 危险确认 / 输入对话框（模态） | `confirm`, `alert`, `danger_confirm`, `prompt` |
| Toast（右下角，约 2.5s 淡出） | `toast`, `toast_success`, `toast_error`, `toast_kind`, `show_toasts`, `ToastHost`, `ToastKind` |
| 右键菜单 | `context_menu`, `menu_item`, `menu_item_enabled`, `menu_label`, `menu_separator` |
| 悬停提示 | `tooltip`, `tooltip_always` |
| 进度条 / 转圈 | `progress_bar`, `progress_bar_ex`, `spinner`, `spinner_with_label` |
| 步进器 | `stepper_f32`, `stepper_i32` |
| 快捷键提示条 | `hotkey_bar` |
| 字段行 | `field_row` |
| 折叠段 | `foldout_section` |
| 弱化 / 强调标签 | `label_muted`, `accent_label` |

主题与字体：`apply_theme`, `apply_theme_with`, `default_theme`, `DebugTheme`, `EditorTheme`, `install_cjk_fonts`。

窗口持久化：`LayoutStore`, `DebugUiLayout`, `WindowLayout`, `show_debug_window`, `debug_window`。

---

## 持久化

- 浮动窗位置、大小、开关、折叠写入 JSON（默认 `<exe_dir>/egui_debug_kit_layout.json`）。
- 全局 `ui_visible` 也会持久化；由宿主自行翻转（见「全局显隐」）。
- `LayoutStore::reset_windows` 可恢复默认几何并刷新 egui Area id。

---

## 仓库结构

| 路径 | 说明 |
|------|------|
| `src/theme.rs` | `DebugTheme` + `apply_theme` |
| `src/fonts.rs` | CJK 字体安装 |
| `src/widgets/` | 可复用控件 |
| `src/window_persist.rs` | `LayoutStore` / `show_debug_window` / 热键辅助 |
| `src/bin/demo.rs` | eframe（glow）画廊 |
| `examples/minimal_panel.rs` | 最小可运行面板 |
| `docs/TUTORIAL.md` | 英文教程 |
| `docs/TUTORIAL_CN.md` | 中文教程 |
| `docs/examples/` | 参考片段 |
| `tokens.json` | 设计 token |
| `interactions.md` | 交互说明 |
| `LICENSE` | MIT 许可全文 |

---

## 许可

以 [MIT License](LICENSE) 授权。

```text
SPDX-License-Identifier: MIT
```

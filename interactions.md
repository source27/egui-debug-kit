# egui Debug Kit — 交互规格

面向 wgpu + egui 引擎调试面板。视觉参考：`/workspace/game-editor-ui`；数字拖拽支持 Shift 精细 / Alt 粗调。

## 布局约定

- **浮动窗**：用 `egui::Window`（可拖标题栏、可折叠、可改大小），不要做成固定左右 Panel 编辑器壳。
- **紧凑 + 直角**：`apply_theme` 默认 radius=0，item_spacing / window_margin / button_padding 已收紧。

## 数字 scrub（`drag_f32`）

| 操作 | 行为 |
|------|------|
| 水平拖拽 | 按 `speed`（默认 `0.1`）改值 |
| **Shift**（仅此修饰键） | 精细：速度 ÷ 10（egui `DragValue` 内建） |
| **Alt** | 粗调：传入速度 × 10 |
| 单击后键入 | 直接输入数字，回车确认 |
| `min` / `max` | 可选钳制范围 |

默认小数：最多 4 位；`DragF32Options::decimals` 可固定位数。

## Vector3（`vec3_field`）

- 三个轴并排：彩色徽标 **X / Y / Z**（红 `#c74e39` / 绿 `#6a9b39` / 蓝 `#3a7ec4`）+ 各自的 `drag_f32`。
- 每个轴独立 scrub，修饰键规则同上。
- `speed` 由调用方传入（位置常用 `0.05`–`0.1`，旋转可用 `0.5`）。

## 颜色（`color_edit`）

- 色块按钮：打开 egui 取色器（sRGBA）。
- 旁路 hex 文本：`#RRGGBB` 或 `#RRGGBBAA`（大小写均可）；非法输入在未形成合法 hex 前忽略。

## Foldout（`foldout_section`）

- 基于 `CollapsingHeader`；`default_open` 控制首次展开。
- 标题用亮色文字；状态由 egui Id 记忆。

## Toggle（`toggle_row`）

- 左侧轨道开关 + 右侧标签，用于布尔调试开关。

## Status chip（`status_chip`）

- `Ready` / `Warn` / `Error` 三种芯片，半透明底 + 彩色描边。

## 按钮

签名均为 `(ui, text, enabled) -> Response`。`enabled=false` 时变灰、不可点、无手型光标。

| 函数 | 用途 |
|------|------|
| `primary_button` | 主操作（accent 蓝） |
| `secondary_button` | 次要（raised 灰） |
| `ghost_button` | 低强调描边 |
| `danger_button` | 破坏性操作（红） |

## 文本 / Tab / 选择

| 函数 | 说明 |
|------|------|
| `text_field(ui, &mut String, enabled)` | 单行输入；禁用变灰 |
| `multiline(ui, &mut String, min_rows, enabled)` | 多行 |
| `tabs(ui, &[&str], &mut usize)` | 顶端横条 Tab；内容由调用方画 |
| `combo(ui, id_salt, &mut usize, &[&str], enabled)` | 下拉选索引 |
| `slider_f32(ui, &mut f32, range, enabled)` | 浮点滑条 |
| `checkbox_row` / `radio_row` | 复选 / 单选行（带 `enabled`） |
| `tree_node(ui, id, label, &mut open, add_contents)` | 树节点 |
| `separator(ui)` | 全宽 1px 分隔线 |
| `toolbar(ui, \|ui\| { … })` | 抬起底色的横向工具条 |

## 在引擎 egui pass 中复用

1. 引擎侧已有 wgpu + `egui-wgpu` / `egui_winit` 集成时，**不要**依赖 demo 的 eframe 窗口。
2. 每帧（或初始化时）调用：
   ```rust
   egui_debug_kit::apply_theme(&ctx);
   ```
3. 在 debug pass 的 `Ui` 里直接调用控件：
   ```rust
   egui_debug_kit::field_row(ui, "Position", |ui| {
       egui_debug_kit::vec3_field(ui, &mut pos, 0.1);
   });
   ```
4. 把 `Vec3` 在边界拷贝进引擎自己的 `glam::Vec3` / 自定义类型。
5. 完整编辑器壳（Hierarchy / Viewport / Console）后置；本库只服务 **debug / 调参面板**。

## 控件清单

- `label_muted` / `accent_label`
- `primary_button` / `secondary_button` / `ghost_button` / `danger_button`（均带 `enabled`）
- `text_field` / `multiline`
- `tabs` / `combo` / `slider_f32`
- `checkbox_row` / `radio_row`
- `tree_node` / `separator` / `toolbar`
- `drag_f32` (+ `DragF32Options`)
- `vec3_field` (+ `Vec3`)
- `color_edit`
- `foldout_section`
- `status_chip` (+ `StatusKind`)
- `toggle_row`
- `search_field`
- `size_field`
- `field_row`（布局辅助）
- `apply_theme` / `apply_theme_with` / `DebugTheme`（`EditorTheme` 为兼容别名）


## 布局持久化

- 模块：`egui_debug_kit::window_persist`（`LayoutStore` / `WindowLayout` / `DebugUiLayout`）。
- 文件：默认 `<exe_dir>/egui_debug_kit_layout.json`（也可用 `LayoutStore::load_or_default_at`）。
- 保存：脏数据约 500ms 防抖写盘；demo 退出时 `save_now`。
- 恢复：首次帧用 `current_pos` + `default_size` + `CollapsingState` 种子注入 egui；之后由 egui 内存接管，每帧 `harvest` 回写。

## 全局显隐

- `DebugUiLayout::ui_visible`：总开关；隐藏时不绘制各窗，保留各自 `open` / 几何。
- **库不注册快捷键**。由宿主/引擎自行绑定（demo 示例：`` ` `` / F1）。


## 交互对照

| 参考交互 | 本库 | 行为 |
|-------|------|------|
| InputNumber + bar | `drag_f32` (`show_bar`) | 水平拖 scrub；有限 min/max 时画填充条；Shift=细 / Alt=粗；等宽数字 |
| InputColor | `color_edit` | 色块取色 + hex |
| InputVec | `vec3_field` | X/Y/Z 彩色轴 + scrub |
| InputSwitch | `toggle_row` | 轨道开关，开/关强对比 |
| InputSize | `size_field` | W/H + 锁比例 |
| InputButton | `primary/secondary/ghost/danger_button` | 悬停/按下分色 + 按下内陷 |

视觉：窗口更深、控件抬起、hover 更亮、active 更深；**圆角恒为 0**。



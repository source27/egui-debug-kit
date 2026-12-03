//! Optional CJK font install for Chinese UI labels.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use egui::{FontData, FontDefinitions, FontFamily};

static WARNED_MISSING: AtomicBool = AtomicBool::new(false);

/// Candidate font files: Windows first, then common Linux Noto paths.
/// Tuple is `(path, TTC face index)` — index `2` is typically SC in Noto Sans CJK OTC.
fn cjk_candidates() -> Vec<(PathBuf, u32)> {
    let mut out = Vec::new();
    for name in ["msyh.ttc", "msyhbd.ttc", "simhei.ttf", "simsun.ttc", "msyh.ttf"] {
        out.push((PathBuf::from(r"C:\Windows\Fonts").join(name), 0));
    }
    for (path, idx) in [
        ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
        ("/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc", 2),
        ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 2),
        ("/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf", 0),
        ("/usr/share/fonts/opentype/noto/NotoSansSC-Regular.otf", 0),
    ] {
        out.push((PathBuf::from(path), idx));
    }
    out
}

/// Install a CJK font into `ctx` as primary Proportional (+ Monospace fallback).
///
/// Returns the path used, or `None` if none found (prints a one-shot warning).
pub fn install_cjk_fonts(ctx: &egui::Context) -> Option<PathBuf> {
    for (path, index) in cjk_candidates() {
        if let Some(used) = try_install(ctx, &path, index) {
            return Some(used);
        }
    }
    if !WARNED_MISSING.swap(true, Ordering::Relaxed) {
        eprintln!(
            "[egui_debug_kit] no CJK font found (tried msyh/simhei/Noto Sans CJK); Chinese glyphs may be missing"
        );
    }
    None
}

fn try_install(ctx: &egui::Context, path: &Path, index: u32) -> Option<PathBuf> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() < 100 {
        return None;
    }
    let mut data = FontData::from_owned(bytes);
    data.index = index;

    let name = format!("egui_debug_kit_cjk_{index}");
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert(name.clone(), std::sync::Arc::new(data));
    if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
        prop.insert(0, name.clone());
    }
    if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
        mono.push(name);
    }
    ctx.set_fonts(fonts);
    eprintln!(
        "[egui_debug_kit] CJK font loaded: {} (face index {index})",
        path.display()
    );
    Some(path.to_path_buf())
}

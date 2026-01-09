use eframe::egui;
use std::path::Path;

pub(crate) fn setup_fonts(ctx: &egui::Context) -> Result<(), String> {
    let zed_mono_bytes = read_asset_bytes("assets/fonts/zed-mono/zed-mono-regular.ttf")?;
    let noto_sans_jp_bytes = read_asset_bytes("assets/fonts/noto-sans-jp/NotoSansJP[wght].ttf")?;

    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "zed_mono".to_string(),
        egui::FontData::from_owned(zed_mono_bytes),
    );
    fonts.font_data.insert(
        "noto_sans_jp".to_string(),
        egui::FontData::from_owned(noto_sans_jp_bytes),
    );

    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        let Some(names) = fonts.families.get_mut(&family) else {
            continue;
        };

        names.insert(0, "noto_sans_jp".to_string());
        names.insert(0, "zed_mono".to_string());
    }

    ctx.set_fonts(fonts);
    Ok(())
}

fn read_asset_bytes(relative_path: &str) -> Result<Vec<u8>, String> {
    let try_read = |path: &Path| {
        std::fs::read(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))
    };

    if let Ok(bytes) = try_read(Path::new(relative_path)) {
        return Ok(bytes);
    }

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    if let Some(exe_dir) = exe_dir {
        let path = exe_dir.join(relative_path);
        if let Ok(bytes) = try_read(&path) {
            return Ok(bytes);
        }
    }

    Err(format!(
        "Font assets not found: {relative_path} (run from repo root or place assets next to the executable)"
    ))
}


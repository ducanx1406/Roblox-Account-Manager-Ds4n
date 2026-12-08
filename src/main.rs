#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use ram_ds4n::app::RamDs4nApp;
use ram_ds4n::{APP_CREDIT, APP_NAME};
use std::path::Path;
use std::sync::Arc;

fn configure_windows_vietnamese_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let segoe = Path::new(r"C:\Windows\Fonts\segoeui.ttf");
    if let Ok(bytes) = std::fs::read(segoe) {
        fonts.font_data.insert(
            "segoe_ui".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        if let Some(prop) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            prop.insert(0, "segoe_ui".to_owned());
        }
    }
    let consola = Path::new(r"C:\Windows\Fonts\consola.ttf");
    if let Ok(bytes) = std::fs::read(consola) {
        fonts.font_data.insert(
            "consolas".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            mono.insert(0, "consolas".to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

/// Generates the classic RAM white-circle + two-person silhouette window icon.
fn generate_app_icon() -> egui::IconData {
    let w = 64usize;
    let h = 64usize;
    let mut rgba = vec![0u8; w * h * 4];
    let cx = 31.5_f32;
    let cy = 31.5_f32;

    for y in 0..h {
        for x in 0..w {
            let fx = x as f32;
            let fy = y as f32;
            let dist = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if dist > 29.0 {
                continue;
            }
            let idx = (y * w + x) * 4;

            // White outer badge circle
            let mut dark = false;

            // Back person (right): head at (39, 23), shoulders ellipse at (40, 41)
            let head2 = ((fx - 39.5).powi(2) + (fy - 23.0).powi(2)).sqrt() <= 6.2;
            let body2 = ((fx - 40.5) / 11.0).powi(2) + ((fy - 42.5) / 9.5).powi(2) <= 1.0 && fy <= 45.5;

            // Front person (left): head at (25, 22), shoulders ellipse at (25, 42)
            let head1 = ((fx - 25.0).powi(2) + (fy - 22.0).powi(2)).sqrt() <= 7.2;
            let body1 = ((fx - 25.0) / 13.0).powi(2) + ((fy - 43.5) / 10.5).powi(2) <= 1.0 && fy <= 47.0;
            // White halo separating front person from back person
            let halo1 = ((fx - 25.0).powi(2) + (fy - 22.0).powi(2)).sqrt() <= 9.2
                || (((fx - 25.0) / 15.0).powi(2) + ((fy - 43.5) / 12.2).powi(2) <= 1.0 && fy <= 48.0);

            if head1 || body1 || ((head2 || body2) && !halo1) {
                dark = true;
            }

            let val = if dark { 18u8 } else { 246u8 };
            rgba[idx] = val;
            rgba[idx + 1] = val;
            rgba[idx + 2] = val;
            rgba[idx + 3] = 255;
        }
    }

    egui::IconData {
        rgba,
        width: w as u32,
        height: h as u32,
    }
}

fn run_self_test() -> Result<(), String> {
    let enc = ram_ds4n::crypto::dpapi_encrypt(b"ds4n-v2-selftest")?;
    let dec = ram_ds4n::crypto::dpapi_decrypt(&enc)?;
    if dec != b"ds4n-v2-selftest" {
        return Err("DPAPI self-test mismatch".into());
    }
    let _player = ram_ds4n::roblox::discover_player_exe(None);
    let _procs = ram_ds4n::multi_instance::list_roblox_processes();
    let presets = ram_ds4n::theme::ThemeConfig::presets();
    if presets.len() < 7 {
        return Err("Missing v2 theme presets".into());
    }
    Ok(())
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--self-test") {
        match run_self_test() {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("SELF-TEST FAILED: {e}");
                std::process::exit(1);
            }
        }
    }

    let title = format!("{APP_NAME} • cre: {APP_CREDIT}");
    let viewport = egui::ViewportBuilder::default()
        .with_title(&title)
        .with_inner_size([792.0, 310.0])
        .with_min_inner_size([784.0, 302.0])
        .with_icon(Arc::new(generate_app_icon()));

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        &title,
        options,
        Box::new(|cc| {
            configure_windows_vietnamese_fonts(&cc.egui_ctx);
            Ok(Box::new(RamDs4nApp::new(cc)))
        }),
    )
}

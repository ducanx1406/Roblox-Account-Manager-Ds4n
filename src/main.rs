#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use ram_ds4n::app::RamDs4nApp;
use ram_ds4n::{APP_CREDIT, APP_NAME, APP_VERSION};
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

/// Generates a crisp 64x64 RGBA multi-window badge icon for the window & taskbar.
fn generate_app_icon() -> egui::IconData {
    let w = 64usize;
    let h = 64usize;
    let mut rgba = vec![0u8; w * h * 4];

    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            // Rounded square mask
            let dx = if x < 10 {
                10 - x
            } else if x >= w - 10 {
                x - (w - 11)
            } else {
                0
            };
            let dy = if y < 10 {
                10 - y
            } else if y >= h - 10 {
                y - (h - 11)
            } else {
                0
            };
            if dx * dx + dy * dy > 100 {
                continue;
            }

            // Deep cyber-blue gradient background
            let r = (16 + (x * 20) / w) as u8;
            let g = (28 + (y * 50) / h) as u8;
            let b = (56 + (y * 90) / h) as u8;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = 255;

            // Back window outline (top-right offset)
            let in_back = (22..=50).contains(&x)
                && (12..=38).contains(&y)
                && (x <= 24 || x >= 48 || y <= 16 || y >= 36);
            if in_back {
                rgba[idx] = 95;
                rgba[idx + 1] = 185;
                rgba[idx + 2] = 255;
            }

            // Front window card (bottom-left)
            if (12..=44).contains(&x) && (22..=50).contains(&y) {
                if y <= 27 {
                    rgba[idx] = 56;
                    rgba[idx + 1] = 152;
                    rgba[idx + 2] = 255;
                } else if x <= 14 || x >= 42 || y >= 48 {
                    rgba[idx] = 86;
                    rgba[idx + 1] = 172;
                    rgba[idx + 2] = 255;
                } else {
                    rgba[idx] = 20;
                    rgba[idx + 1] = 26;
                    rgba[idx + 2] = 38;
                }
            }
        }
    }

    egui::IconData {
        rgba,
        width: w as u32,
        height: h as u32,
    }
}

fn run_self_test() -> Result<(), String> {
    let enc = ram_ds4n::crypto::dpapi_encrypt(b"ds4n-selftest")?;
    let dec = ram_ds4n::crypto::dpapi_decrypt(&enc)?;
    if dec != b"ds4n-selftest" {
        return Err("DPAPI self-test mismatch".into());
    }
    let _player = ram_ds4n::roblox::discover_player_exe(None);
    let _procs = ram_ds4n::multi_instance::list_roblox_processes();
    let presets = ram_ds4n::theme::ThemeConfig::presets();
    if presets.len() < 6 {
        return Err("Missing theme presets".into());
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

    let title = format!("{APP_NAME} v{APP_VERSION} • by {APP_CREDIT}");
    let viewport = egui::ViewportBuilder::default()
        .with_title(&title)
        .with_inner_size([1100.0, 680.0])
        .with_min_inner_size([880.0, 560.0])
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

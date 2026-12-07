use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ThemeConfig {
    pub preset_name: String,
    pub dark_mode: bool,
    pub window_bg: [u8; 3],
    pub panel_bg: [u8; 3],
    pub account_bg: [u8; 3],
    pub account_fg: [u8; 3],
    pub text_primary: [u8; 3],
    pub text_muted: [u8; 3],
    pub accent: [u8; 3],
    pub button_bg: [u8; 3],
    pub button_fg: [u8; 3],
    pub input_bg: [u8; 3],
    pub input_fg: [u8; 3],
    pub border_color: [u8; 3],
    pub corner_radius: u8,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self::ds4n_cyber_dark()
    }
}

impl ThemeConfig {
    pub fn ds4n_cyber_dark() -> Self {
        Self {
            preset_name: "Ds4n Cyber Dark".into(),
            dark_mode: true,
            window_bg: [13, 17, 23],
            panel_bg: [22, 27, 36],
            account_bg: [17, 21, 29],
            account_fg: [235, 240, 248],
            text_primary: [236, 240, 248],
            text_muted: [142, 152, 172],
            accent: [56, 152, 255],
            button_bg: [30, 37, 50],
            button_fg: [238, 242, 250],
            input_bg: [12, 15, 21],
            input_fg: [238, 242, 250],
            border_color: [52, 62, 82],
            corner_radius: 6,
        }
    }

    pub fn ram_classic_dark_orange() -> Self {
        Self {
            preset_name: "RAM Classic Dark Orange".into(),
            dark_mode: true,
            window_bg: [24, 24, 24],
            panel_bg: [30, 30, 30],
            account_bg: [10, 10, 10],
            account_fg: [240, 240, 240],
            text_primary: [242, 242, 242],
            text_muted: [168, 168, 168],
            accent: [255, 110, 20],
            button_bg: [22, 22, 22],
            button_fg: [245, 245, 245],
            input_bg: [12, 12, 12],
            input_fg: [245, 245, 245],
            border_color: [230, 98, 18],
            corner_radius: 2,
        }
    }

    pub fn multiroblox_midnight() -> Self {
        Self {
            preset_name: "MultiRoblox Midnight".into(),
            dark_mode: true,
            window_bg: [14, 16, 22],
            panel_bg: [28, 32, 42],
            account_bg: [20, 24, 32],
            account_fg: [236, 239, 246],
            text_primary: [236, 239, 246],
            text_muted: [138, 146, 164],
            accent: [72, 210, 140],
            button_bg: [36, 41, 54],
            button_fg: [236, 239, 246],
            input_bg: [12, 14, 19],
            input_fg: [236, 239, 246],
            border_color: [52, 58, 74],
            corner_radius: 6,
        }
    }

    pub fn catppuccin_mocha() -> Self {
        Self {
            preset_name: "Catppuccin Mocha".into(),
            dark_mode: true,
            window_bg: [30, 30, 46],
            panel_bg: [36, 39, 58],
            account_bg: [24, 24, 37],
            account_fg: [205, 214, 244],
            text_primary: [205, 214, 244],
            text_muted: [147, 153, 178],
            accent: [203, 166, 247],
            button_bg: [49, 50, 68],
            button_fg: [205, 214, 244],
            input_bg: [17, 17, 27],
            input_fg: [205, 214, 244],
            border_color: [88, 91, 112],
            corner_radius: 8,
        }
    }

    pub fn emerald_matrix() -> Self {
        Self {
            preset_name: "Emerald Matrix".into(),
            dark_mode: true,
            window_bg: [11, 18, 16],
            panel_bg: [19, 31, 27],
            account_bg: [14, 23, 20],
            account_fg: [226, 248, 238],
            text_primary: [226, 248, 238],
            text_muted: [132, 176, 158],
            accent: [16, 185, 129],
            button_bg: [24, 42, 36],
            button_fg: [230, 250, 240],
            input_bg: [9, 14, 12],
            input_fg: [230, 250, 240],
            border_color: [38, 86, 68],
            corner_radius: 6,
        }
    }

    pub fn clean_light() -> Self {
        Self {
            preset_name: "Clean Light".into(),
            dark_mode: false,
            window_bg: [244, 246, 250],
            panel_bg: [255, 255, 255],
            account_bg: [255, 255, 255],
            account_fg: [24, 32, 48],
            text_primary: [24, 32, 48],
            text_muted: [100, 112, 132],
            accent: [37, 99, 235],
            button_bg: [234, 238, 246],
            button_fg: [24, 32, 48],
            input_bg: [255, 255, 255],
            input_fg: [24, 32, 48],
            border_color: [203, 213, 225],
            corner_radius: 6,
        }
    }

    pub fn presets() -> Vec<Self> {
        vec![
            Self::ds4n_cyber_dark(),
            Self::ram_classic_dark_orange(),
            Self::multiroblox_midnight(),
            Self::catppuccin_mocha(),
            Self::emerald_matrix(),
            Self::clean_light(),
        ]
    }

    pub fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Serialize theme lỗi: {e}"))?;
        std::fs::write(path, json).map_err(|e| format!("Lưu theme lỗi: {e}"))
    }

    pub fn apply_to_ctx(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark_mode {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        let radius = CornerRadius::same(self.corner_radius.min(16));
        let win_bg = to_c32(self.window_bg);
        let panel = to_c32(self.panel_bg);
        let text = to_c32(self.text_primary);
        let accent = to_c32(self.accent);
        let btn_bg = to_c32(self.button_bg);
        let btn_fg = to_c32(self.button_fg);
        let inp_bg = to_c32(self.input_bg);
        let border = to_c32(self.border_color);

        visuals.window_fill = panel;
        visuals.panel_fill = win_bg;
        visuals.extreme_bg_color = inp_bg;
        visuals.faint_bg_color = to_c32(self.account_bg);
        visuals.override_text_color = None;
        visuals.window_corner_radius = radius;
        visuals.window_stroke = Stroke::new(1.0_f32, border);

        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(
            self.accent[0],
            self.accent[1],
            self.accent[2],
            90,
        );
        visuals.selection.stroke = Stroke::new(1.5_f32, accent);

        visuals.widgets.noninteractive.bg_fill = panel;
        visuals.widgets.noninteractive.weak_bg_fill = panel;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, text);
        visuals.widgets.noninteractive.corner_radius = radius;

        visuals.widgets.open.bg_fill = inp_bg;
        visuals.widgets.open.weak_bg_fill = inp_bg;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, accent);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, to_c32(self.input_fg));
        visuals.widgets.open.corner_radius = radius;

        visuals.widgets.inactive.bg_fill = btn_bg;
        visuals.widgets.inactive.weak_bg_fill = btn_bg;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, btn_fg);
        visuals.widgets.inactive.corner_radius = radius;

        let hover_bg = brighten(self.button_bg, if self.dark_mode { 18 } else { -12 });
        visuals.widgets.hovered.bg_fill = to_c32(hover_bg);
        visuals.widgets.hovered.weak_bg_fill = to_c32(hover_bg);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, btn_fg);
        visuals.widgets.hovered.corner_radius = radius;

        visuals.widgets.active.bg_fill = accent;
        visuals.widgets.active.weak_bg_fill = accent;
        visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
        visuals.widgets.active.corner_radius = radius;

        ctx.set_visuals(visuals);
    }
}

pub fn to_c32(rgb: [u8; 3]) -> Color32 {
    Color32::from_rgb(rgb[0], rgb[1], rgb[2])
}

fn brighten(rgb: [u8; 3], delta: i16) -> [u8; 3] {
    [
        (rgb[0] as i16 + delta).clamp(0, 255) as u8,
        (rgb[1] as i16 + delta).clamp(0, 255) as u8,
        (rgb[2] as i16 + delta).clamp(0, 255) as u8,
    ]
}

pub fn rgb_to_hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

pub fn parse_hex_rgb(hex: &str) -> Option<[u8; 3]> {
    let clean = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if clean.len() != 6 || !clean.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
    let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
    let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
    Some([r, g, b])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_color_roundtrip_and_invalid_input_handling() {
        assert_eq!(rgb_to_hex([56, 152, 255]), "#3898FF");
        assert_eq!(parse_hex_rgb("#3898ff"), Some([56, 152, 255]));
        assert_eq!(parse_hex_rgb("FF6A00"), Some([255, 106, 0]));
        assert_eq!(parse_hex_rgb("#GGGGGG"), None);
        assert_eq!(parse_hex_rgb("#12345"), None);
    }

    #[test]
    fn parse_hex_rgb_never_panics_on_vietnamese_ime_multibyte_utf8() {
        // 6-byte UTF-8 strings produced by Telex/Unikey that slice mid-codepoint if unchecked
        assert_eq!(parse_hex_rgb("#1đ234"), None);
        assert_eq!(parse_hex_rgb("#123ệ"), None);
        assert_eq!(parse_hex_rgb("#àáâ"), None);
    }

    #[test]
    fn theme_presets_and_persistence_roundtrip() {
        let presets = ThemeConfig::presets();
        assert!(presets.len() >= 6);
        assert_eq!(presets[0].preset_name, "Ds4n Cyber Dark");

        let dir = std::env::temp_dir().join(format!("ram_ds4n_theme_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("theme.json");

        let mut custom = presets[1].clone();
        custom.accent = [12, 234, 99];
        custom.save_to(&file).expect("save theme");

        let loaded = ThemeConfig::load_from(&file);
        assert_eq!(loaded.accent, [12, 234, 99]);
        assert_eq!(loaded.preset_name, presets[1].preset_name);

        let _ = std::fs::remove_dir_all(&dir);
    }
}

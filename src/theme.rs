use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ThemeConfig {
    pub preset_name: String,
    pub dark_mode: bool,
    pub show_headers: bool,
    pub dark_top_bar: bool,
    pub window_bg: [u8; 3],
    pub panel_bg: [u8; 3],
    pub account_bg: [u8; 3],
    pub account_fg: [u8; 3],
    pub header_bg: [u8; 3],
    pub header_fg: [u8; 3],
    pub group_header_color: [u8; 3],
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
        Self::ram_dark_default()
    }
}

impl ThemeConfig {
    /// Exact classic Roblox Account Manager dark theme matching the reference screenshot.
    pub fn ram_dark_default() -> Self {
        Self {
            preset_name: "RAM Dark (Default)".into(),
            dark_mode: true,
            show_headers: true,
            dark_top_bar: true,
            window_bg: [34, 34, 34],
            panel_bg: [34, 34, 34],
            account_bg: [25, 27, 32],
            account_fg: [242, 242, 242],
            header_bg: [255, 255, 255],
            header_fg: [15, 15, 15],
            group_header_color: [45, 118, 185],
            text_primary: [240, 240, 240],
            text_muted: [170, 170, 170],
            accent: [0, 120, 215],
            button_bg: [39, 39, 39],
            button_fg: [240, 240, 240],
            input_bg: [51, 51, 51],
            input_fg: [242, 242, 242],
            border_color: [66, 66, 66],
            corner_radius: 0,
        }
    }

    pub fn ds4n_cyber_dark() -> Self {
        Self {
            preset_name: "Ds4n Cyber Dark".into(),
            dark_mode: true,
            show_headers: true,
            dark_top_bar: true,
            window_bg: [13, 17, 23],
            panel_bg: [22, 27, 36],
            account_bg: [17, 21, 29],
            account_fg: [235, 240, 248],
            header_bg: [26, 33, 46],
            header_fg: [225, 232, 245],
            group_header_color: [56, 152, 255],
            text_primary: [236, 240, 248],
            text_muted: [142, 152, 172],
            accent: [56, 152, 255],
            button_bg: [30, 37, 50],
            button_fg: [238, 242, 250],
            input_bg: [18, 23, 32],
            input_fg: [238, 242, 250],
            border_color: [52, 62, 82],
            corner_radius: 4,
        }
    }

    pub fn ram_classic_dark_orange() -> Self {
        Self {
            preset_name: "RAM Classic Dark Orange".into(),
            dark_mode: true,
            show_headers: false,
            dark_top_bar: true,
            window_bg: [24, 24, 24],
            panel_bg: [24, 24, 24],
            account_bg: [10, 10, 10],
            account_fg: [240, 240, 240],
            header_bg: [28, 28, 28],
            header_fg: [240, 240, 240],
            group_header_color: [45, 118, 185],
            text_primary: [242, 242, 242],
            text_muted: [168, 168, 168],
            accent: [0, 145, 215],
            button_bg: [22, 22, 22],
            button_fg: [245, 245, 245],
            input_bg: [16, 16, 16],
            input_fg: [245, 245, 245],
            border_color: [230, 98, 18],
            corner_radius: 0,
        }
    }

    pub fn multiroblox_midnight() -> Self {
        Self {
            preset_name: "MultiRoblox Midnight".into(),
            dark_mode: true,
            show_headers: true,
            dark_top_bar: true,
            window_bg: [14, 16, 22],
            panel_bg: [24, 28, 38],
            account_bg: [20, 24, 32],
            account_fg: [236, 239, 246],
            header_bg: [32, 37, 50],
            header_fg: [236, 239, 246],
            group_header_color: [72, 210, 140],
            text_primary: [236, 239, 246],
            text_muted: [138, 146, 164],
            accent: [72, 210, 140],
            button_bg: [36, 41, 54],
            button_fg: [236, 239, 246],
            input_bg: [18, 21, 29],
            input_fg: [236, 239, 246],
            border_color: [52, 58, 74],
            corner_radius: 4,
        }
    }

    pub fn catppuccin_mocha() -> Self {
        Self {
            preset_name: "Catppuccin Mocha".into(),
            dark_mode: true,
            show_headers: true,
            dark_top_bar: true,
            window_bg: [30, 30, 46],
            panel_bg: [36, 39, 58],
            account_bg: [24, 24, 37],
            account_fg: [205, 214, 244],
            header_bg: [49, 50, 68],
            header_fg: [205, 214, 244],
            group_header_color: [137, 180, 250],
            text_primary: [205, 214, 244],
            text_muted: [147, 153, 178],
            accent: [203, 166, 247],
            button_bg: [49, 50, 68],
            button_fg: [205, 214, 244],
            input_bg: [17, 17, 27],
            input_fg: [205, 214, 244],
            border_color: [88, 91, 112],
            corner_radius: 4,
        }
    }

    pub fn emerald_matrix() -> Self {
        Self {
            preset_name: "Emerald Matrix".into(),
            dark_mode: true,
            show_headers: true,
            dark_top_bar: true,
            window_bg: [11, 18, 16],
            panel_bg: [19, 31, 27],
            account_bg: [14, 23, 20],
            account_fg: [226, 248, 238],
            header_bg: [24, 42, 36],
            header_fg: [226, 248, 238],
            group_header_color: [52, 211, 153],
            text_primary: [226, 248, 238],
            text_muted: [132, 176, 158],
            accent: [16, 185, 129],
            button_bg: [24, 42, 36],
            button_fg: [230, 250, 240],
            input_bg: [15, 25, 22],
            input_fg: [230, 250, 240],
            border_color: [38, 86, 68],
            corner_radius: 2,
        }
    }

    pub fn clean_light() -> Self {
        Self {
            preset_name: "Clean Light".into(),
            dark_mode: false,
            show_headers: true,
            dark_top_bar: false,
            window_bg: [240, 240, 240],
            panel_bg: [246, 246, 246],
            account_bg: [255, 255, 255],
            account_fg: [20, 24, 32],
            header_bg: [255, 255, 255],
            header_fg: [20, 24, 32],
            group_header_color: [25, 105, 185],
            text_primary: [20, 24, 32],
            text_muted: [95, 105, 120],
            accent: [0, 120, 215],
            button_bg: [225, 225, 225],
            button_fg: [20, 24, 32],
            input_bg: [255, 255, 255],
            input_fg: [20, 24, 32],
            border_color: [173, 173, 173],
            corner_radius: 0,
        }
    }

    pub fn presets() -> Vec<Self> {
        vec![
            Self::ram_dark_default(),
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
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(5.0, 4.0);
        style.spacing.button_padding = egui::vec2(6.0, 2.5);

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
            180,
        );
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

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

        let hover_bg = brighten(self.button_bg, if self.dark_mode { 14 } else { -12 });
        visuals.widgets.hovered.bg_fill = to_c32(hover_bg);
        visuals.widgets.hovered.weak_bg_fill = to_c32(hover_bg);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, btn_fg);
        visuals.widgets.hovered.corner_radius = radius;

        visuals.widgets.active.bg_fill = accent;
        visuals.widgets.active.weak_bg_fill = accent;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        visuals.widgets.active.corner_radius = radius;

        style.visuals = visuals;
        ctx.set_style(style);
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
        assert_eq!(parse_hex_rgb("#1đ234"), None);
        assert_eq!(parse_hex_rgb("#123ệ"), None);
        assert_eq!(parse_hex_rgb("#àáâ"), None);
    }

    #[test]
    fn theme_presets_and_persistence_roundtrip() {
        let presets = ThemeConfig::presets();
        assert!(presets.len() >= 7);
        assert_eq!(presets[0].preset_name, "RAM Dark (Default)");
        assert_eq!(presets[0].corner_radius, 0);
        assert!(presets[0].show_headers);
        assert!(presets[0].dark_top_bar);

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

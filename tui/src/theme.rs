use anyhow::{Context, Result};
use ratatui::style::Color;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct PywalColors {
    pub wallpaper: Option<String>,
    pub colors: PywalColorMap,
    pub special: PywalSpecial,
}

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct PywalSpecial {
    pub background: String,
    pub foreground: String,
    pub cursor: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PywalColorMap {
    pub color0: String,
    pub color1: String,
    pub color2: String,
    pub color3: String,
    pub color4: String,
    pub color5: String,
    pub color6: String,
    pub color7: String,
    pub color8: String,
    pub color9: String,
    pub color10: String,
    pub color11: String,
    pub color12: String,
    pub color13: String,
    pub color14: String,
    pub color15: String,
}

impl PywalColors {
    pub fn cache_path() -> PathBuf {
        dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("wal")
            .join("colors.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::cache_path();
        let contents = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read pywal colors: {}", path.display()))?;
        serde_json::from_str(&contents).with_context(|| "Failed to parse pywal colors.json")
    }

    pub fn all_colors(&self) -> Vec<&str> {
        vec![
            &self.colors.color0,
            &self.colors.color1,
            &self.colors.color2,
            &self.colors.color3,
            &self.colors.color4,
            &self.colors.color5,
            &self.colors.color6,
            &self.colors.color7,
            &self.colors.color8,
            &self.colors.color9,
            &self.colors.color10,
            &self.colors.color11,
            &self.colors.color12,
            &self.colors.color13,
            &self.colors.color14,
            &self.colors.color15,
        ]
    }
}

pub fn hex_to_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    if hex.len() >= 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        Color::Rgb(r, g, b)
    } else {
        Color::White
    }
}

/// Theme colors resolved for TUI rendering
#[allow(dead_code)]
pub struct TuiTheme {
    pub bg: Color,
    pub fg: Color,
    pub accent: Color,
    pub highlight: Color,
    pub subtle: Color,
    pub error: Color,
    pub success: Color,
}

impl TuiTheme {
    pub fn from_pywal(colors: &PywalColors) -> Self {
        Self {
            bg: hex_to_color(&colors.special.background),
            fg: hex_to_color(&colors.special.foreground),
            accent: hex_to_color(&colors.colors.color4),
            highlight: hex_to_color(&colors.colors.color2),
            subtle: hex_to_color(&colors.colors.color8),
            error: hex_to_color(&colors.colors.color1),
            success: hex_to_color(&colors.colors.color2),
        }
    }

    pub fn default_fallback() -> Self {
        Self {
            bg: Color::Rgb(30, 30, 46),
            fg: Color::Rgb(205, 214, 244),
            accent: Color::Rgb(137, 180, 250),
            highlight: Color::Rgb(166, 227, 161),
            subtle: Color::Rgb(88, 91, 112),
            error: Color::Rgb(243, 139, 168),
            success: Color::Rgb(166, 227, 161),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_to_color_standard() {
        assert_eq!(hex_to_color("#FF0000"), Color::Rgb(255, 0, 0));
    }

    #[test]
    fn hex_to_color_lowercase() {
        assert_eq!(hex_to_color("#00ff00"), Color::Rgb(0, 255, 0));
    }

    #[test]
    fn hex_to_color_no_hash() {
        assert_eq!(hex_to_color("0000FF"), Color::Rgb(0, 0, 255));
    }

    #[test]
    fn hex_to_color_short_string_fallback() {
        assert_eq!(hex_to_color("#FFF"), Color::White);
    }

    #[test]
    fn hex_to_color_invalid_hex() {
        assert_eq!(hex_to_color("ZZZZZZ"), Color::Rgb(0, 0, 0));
    }

    fn sample_pywal_json() -> &'static str {
        r##"{
            "wallpaper": "/tmp/wall.png",
            "colors": {
                "color0": "#1a1b26",
                "color1": "#f7768e",
                "color2": "#9ece6a",
                "color3": "#e0af68",
                "color4": "#7aa2f7",
                "color5": "#bb9af7",
                "color6": "#7dcfff",
                "color7": "#a9b1d6",
                "color8": "#414868",
                "color9": "#f7768e",
                "color10": "#9ece6a",
                "color11": "#e0af68",
                "color12": "#7aa2f7",
                "color13": "#bb9af7",
                "color14": "#7dcfff",
                "color15": "#c0caf5"
            },
            "special": {
                "background": "#1a1b26",
                "foreground": "#c0caf5",
                "cursor": "#c0caf5"
            }
        }"##
    }

    #[test]
    fn pywal_colors_deserialize() {
        let colors: PywalColors = serde_json::from_str(sample_pywal_json()).unwrap();
        assert_eq!(colors.colors.color0, "#1a1b26");
        assert_eq!(colors.special.foreground, "#c0caf5");
        assert_eq!(colors.wallpaper, Some("/tmp/wall.png".into()));
    }

    #[test]
    fn all_colors_returns_16_in_order() {
        let colors: PywalColors = serde_json::from_str(sample_pywal_json()).unwrap();
        let all = colors.all_colors();
        assert_eq!(all.len(), 16);
        assert_eq!(all[0], "#1a1b26");
        assert_eq!(all[4], "#7aa2f7");
        assert_eq!(all[15], "#c0caf5");
    }

    #[test]
    fn tui_theme_from_pywal_maps_fields() {
        let colors: PywalColors = serde_json::from_str(sample_pywal_json()).unwrap();
        let theme = TuiTheme::from_pywal(&colors);
        assert_eq!(theme.bg, hex_to_color("#1a1b26"));
        assert_eq!(theme.fg, hex_to_color("#c0caf5"));
        assert_eq!(theme.accent, hex_to_color("#7aa2f7"));
        assert_eq!(theme.error, hex_to_color("#f7768e"));
    }

    #[test]
    fn tui_theme_default_fallback_catppuccin() {
        let theme = TuiTheme::default_fallback();
        assert_eq!(theme.bg, Color::Rgb(30, 30, 46));
        assert_eq!(theme.fg, Color::Rgb(205, 214, 244));
        assert_eq!(theme.accent, Color::Rgb(137, 180, 250));
    }
}

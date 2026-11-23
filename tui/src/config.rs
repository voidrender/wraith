use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub wallpaper_dir: String,
    pub light_mode: bool,
    #[serde(default)]
    pub random_interval: u64,
    #[serde(default)]
    pub awww: AwwwConfig,
    #[serde(default)]
    pub cursor: CursorConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwwwConfig {
    pub transition_type: String,
    pub transition_duration: u32,
    pub transition_fps: u32,
    pub transition_pos: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorConfig {
    pub theme: String,
    pub size: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            wallpaper_dir: "~/Pictures/wallpapers".into(),
            light_mode: false,
            random_interval: 0,
            awww: AwwwConfig::default(),
            cursor: CursorConfig::default(),
        }
    }
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            theme: "Bibata-Modern-Ice".into(),
            size: 24,
        }
    }
}

impl Default for AwwwConfig {
    fn default() -> Self {
        Self {
            transition_type: "grow".into(),
            transition_duration: 3,
            transition_fps: 60,
            transition_pos: "center".into(),
        }
    }
}

impl Config {
    /// `WRAITH_CONFIG` overrides the config location. Tests rely on this to
    /// avoid writing to the real config; it also lets users keep alternate
    /// profiles.
    pub fn config_path() -> PathBuf {
        Self::resolve_config_path(std::env::var_os("WRAITH_CONFIG"))
    }

    fn resolve_config_path(override_path: Option<std::ffi::OsString>) -> PathBuf {
        match override_path {
            Some(path) => PathBuf::from(path),
            None => dirs::config_dir()
                .unwrap_or_else(|| PathBuf::from("~/.config"))
                .join("wraith")
                .join("config.toml"),
        }
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path();
        if path.exists() {
            let contents = std::fs::read_to_string(&path)
                .with_context(|| format!("Failed to read config: {}", path.display()))?;
            toml::from_str(&contents).with_context(|| "Failed to parse config.toml")
        } else {
            let config = Self::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let contents = toml::to_string_pretty(self)?;
        std::fs::write(&path, contents)?;
        Ok(())
    }

    pub fn wallpaper_dir_expanded(&self) -> PathBuf {
        expand_tilde(&self.wallpaper_dir)
    }
}

pub fn expand_tilde(path: &str) -> PathBuf {
    if let Some(stripped) = path.strip_prefix("~/") {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join(stripped)
    } else {
        Path::new(path).to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_tilde_home_prefix() {
        let expanded = expand_tilde("~/Pictures/wallpapers");
        let home = dirs::home_dir().unwrap();
        assert_eq!(expanded, home.join("Pictures/wallpapers"));
    }

    #[test]
    fn expand_tilde_absolute_unchanged() {
        let expanded = expand_tilde("/absolute/path");
        assert_eq!(expanded, PathBuf::from("/absolute/path"));
    }

    #[test]
    fn expand_tilde_relative_unchanged() {
        let expanded = expand_tilde("relative/path");
        assert_eq!(expanded, PathBuf::from("relative/path"));
    }

    #[test]
    fn config_path_honors_override() {
        let path = Config::resolve_config_path(Some("/tmp/wraith-override.toml".into()));
        assert_eq!(path, PathBuf::from("/tmp/wraith-override.toml"));
    }

    #[test]
    fn config_path_defaults_under_config_dir() {
        let path = Config::resolve_config_path(None);
        assert!(path.ends_with("wraith/config.toml"));
    }

    #[test]
    fn config_default_values() {
        let cfg = Config::default();
        assert_eq!(cfg.wallpaper_dir, "~/Pictures/wallpapers");
        assert!(!cfg.light_mode);
        assert_eq!(cfg.random_interval, 0);
        assert_eq!(cfg.awww.transition_type, "grow");
        assert_eq!(cfg.awww.transition_duration, 3);
        assert_eq!(cfg.awww.transition_fps, 60);
        assert_eq!(cfg.awww.transition_pos, "center");
    }

    #[test]
    fn config_toml_roundtrip() {
        let original = Config::default();
        let serialized = toml::to_string_pretty(&original).unwrap();
        let deserialized: Config = toml::from_str(&serialized).unwrap();
        assert_eq!(deserialized.wallpaper_dir, original.wallpaper_dir);
        assert_eq!(deserialized.light_mode, original.light_mode);
        assert_eq!(deserialized.random_interval, original.random_interval);
        assert_eq!(
            deserialized.awww.transition_type,
            original.awww.transition_type
        );
        assert_eq!(
            deserialized.awww.transition_duration,
            original.awww.transition_duration
        );
        assert_eq!(
            deserialized.awww.transition_fps,
            original.awww.transition_fps
        );
        assert_eq!(
            deserialized.awww.transition_pos,
            original.awww.transition_pos
        );
    }
}

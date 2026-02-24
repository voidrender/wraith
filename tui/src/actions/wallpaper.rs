use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::Config;

pub fn scan_wallpapers(config: &Config) -> Result<Vec<PathBuf>> {
    let dir = config.wallpaper_dir_expanded();
    if !dir.exists() {
        bail!("Wallpaper directory does not exist: {}", dir.display());
    }

    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| {
                    matches!(
                        ext.to_lowercase().as_str(),
                        "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp"
                    )
                })
                .unwrap_or(false)
        })
        .collect();

    files.sort();
    Ok(files)
}

pub fn set_wallpaper(path: &Path, config: &Config) -> Result<()> {
    let status = Command::new("swww")
        .arg("img")
        .arg(path)
        .arg("--transition-type")
        .arg(&config.swww.transition_type)
        .arg("--transition-duration")
        .arg(config.swww.transition_duration.to_string())
        .arg("--transition-fps")
        .arg(config.swww.transition_fps.to_string())
        .arg("--transition-pos")
        .arg(&config.swww.transition_pos)
        .status()
        .context("Failed to run swww")?;

    if !status.success() {
        bail!("swww exited with status: {}", status);
    }
    Ok(())
}

pub fn cycle_wallpaper(config: &Config, direction: CycleDirection) -> Result<PathBuf> {
    let wallpapers = scan_wallpapers(config)?;
    if wallpapers.is_empty() {
        bail!("No wallpapers found in {}", config.wallpaper_dir);
    }

    let current = current_wallpaper();
    let current_idx = current
        .as_ref()
        .and_then(|c| wallpapers.iter().position(|w| w == c));

    let next_idx = match (current_idx, direction) {
        (Some(idx), CycleDirection::Next) => (idx + 1) % wallpapers.len(),
        (Some(idx), CycleDirection::Prev) => {
            if idx == 0 {
                wallpapers.len() - 1
            } else {
                idx - 1
            }
        }
        (None, _) => 0,
    };

    let path = &wallpapers[next_idx];
    set_wallpaper(path, config)?;
    Ok(path.clone())
}

pub fn current_wallpaper() -> Option<PathBuf> {
    let path = dirs::cache_dir()?.join("wal").join("colors.json");
    let contents = std::fs::read_to_string(path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&contents).ok()?;
    json.get("wallpaper")?.as_str().map(PathBuf::from)
}

#[derive(Debug, Clone, Copy)]
pub enum CycleDirection {
    Next,
    Prev,
}

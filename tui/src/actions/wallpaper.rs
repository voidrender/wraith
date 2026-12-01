use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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
                .map(|ext| matches!(ext.to_lowercase().as_str(), "jpg" | "jpeg" | "png"))
                .unwrap_or(false)
        })
        .collect();

    files.sort();
    Ok(files)
}

pub fn set_wallpaper(path: &Path, config: &Config) -> Result<()> {
    let status = Command::new("awww")
        .arg("img")
        .arg(path)
        .arg("--transition-type")
        .arg(&config.awww.transition_type)
        .arg("--transition-duration")
        .arg(config.awww.transition_duration.to_string())
        .arg("--transition-fps")
        .arg(config.awww.transition_fps.to_string())
        .arg("--transition-pos")
        .arg(&config.awww.transition_pos)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("Failed to run awww")?;

    if !status.success() {
        bail!("awww exited with status: {}", status);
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

    let next_idx = compute_cycle_index(current_idx, direction, wallpapers.len());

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

pub fn compute_cycle_index(
    current_idx: Option<usize>,
    direction: CycleDirection,
    len: usize,
) -> usize {
    match (current_idx, direction) {
        (Some(idx), CycleDirection::Next) => (idx + 1) % len,
        (Some(idx), CycleDirection::Prev) => {
            if idx == 0 {
                len - 1
            } else {
                idx - 1
            }
        }
        (None, _) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AwwwConfig, Config, CursorConfig};
    use std::fs;
    use tempfile::TempDir;

    fn config_with_dir(dir: &std::path::Path) -> Config {
        Config {
            wallpaper_dir: dir.to_string_lossy().into_owned(),
            light_mode: false,
            random_interval: 0,
            awww: AwwwConfig::default(),
            cursor: CursorConfig::default(),
        }
    }

    #[test]
    fn scan_finds_images() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("a.png"), b"").unwrap();
        fs::write(tmp.path().join("b.jpg"), b"").unwrap();
        fs::write(tmp.path().join("c.jpeg"), b"").unwrap();

        let cfg = config_with_dir(tmp.path());
        let result = scan_wallpapers(&cfg).unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn scan_ignores_non_images() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("a.png"), b"").unwrap();
        fs::write(tmp.path().join("readme.txt"), b"").unwrap();
        fs::write(tmp.path().join("script.sh"), b"").unwrap();

        let cfg = config_with_dir(tmp.path());
        let result = scan_wallpapers(&cfg).unwrap();
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn scan_case_insensitive_extensions() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("a.PNG"), b"").unwrap();
        fs::write(tmp.path().join("b.JpEg"), b"").unwrap();

        let cfg = config_with_dir(tmp.path());
        let result = scan_wallpapers(&cfg).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn scan_skips_formats_wail_cannot_decode() {
        let tmp = TempDir::new().unwrap();
        for name in ["a.png", "b.webp", "c.gif", "d.bmp", "e.jpg"] {
            fs::write(tmp.path().join(name), b"").unwrap();
        }

        let cfg = config_with_dir(tmp.path());
        let result = scan_wallpapers(&cfg).unwrap();
        assert_eq!(
            result,
            vec![tmp.path().join("a.png"), tmp.path().join("e.jpg")]
        );
    }

    #[test]
    fn scan_empty_dir() {
        let tmp = TempDir::new().unwrap();
        let cfg = config_with_dir(tmp.path());
        let result = scan_wallpapers(&cfg).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn scan_missing_dir_errors() {
        let cfg = config_with_dir(std::path::Path::new("/tmp/wraith_nonexistent_dir_test"));
        assert!(scan_wallpapers(&cfg).is_err());
    }

    #[test]
    fn scan_sorted_output() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("c.png"), b"").unwrap();
        fs::write(tmp.path().join("a.png"), b"").unwrap();
        fs::write(tmp.path().join("b.png"), b"").unwrap();

        let cfg = config_with_dir(tmp.path());
        let result = scan_wallpapers(&cfg).unwrap();
        let names: Vec<_> = result
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["a.png", "b.png", "c.png"]);
    }

    #[test]
    fn compute_cycle_next_wraps() {
        assert_eq!(compute_cycle_index(Some(2), CycleDirection::Next, 3), 0);
        assert_eq!(compute_cycle_index(Some(0), CycleDirection::Next, 3), 1);
    }

    #[test]
    fn compute_cycle_prev_wraps() {
        assert_eq!(compute_cycle_index(Some(0), CycleDirection::Prev, 3), 2);
        assert_eq!(compute_cycle_index(Some(2), CycleDirection::Prev, 3), 1);
    }

    #[test]
    fn compute_cycle_none_defaults_to_zero() {
        assert_eq!(compute_cycle_index(None, CycleDirection::Next, 5), 0);
        assert_eq!(compute_cycle_index(None, CycleDirection::Prev, 5), 0);
    }
}

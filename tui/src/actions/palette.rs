use anyhow::{anyhow, bail, Context, Result};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use wail::{Mode, Options, Palette, SlotOrder};

const MAX_DIM: u32 = 256;
const O_NONBLOCK: i32 = 0o4000;
const O_NOCTTY: i32 = 0o400;

/// A palette generated from a wallpaper but not yet written. Callers build it
/// before setting the wallpaper, so an image wail can't decode leaves the
/// desktop unchanged.
pub struct Generated {
    wallpaper: PathBuf,
    palette: Palette,
}

impl Generated {
    pub fn build(wallpaper: &Path, light_mode: bool) -> Result<Self> {
        let wallpaper = resolve_wallpaper(wallpaper)?;
        let image = wail::decode_file(&wallpaper, MAX_DIM)
            .map_err(|e| anyhow!("{}: {e}", wallpaper.display()))?;
        let options = Options {
            mode: if light_mode { Mode::Light } else { Mode::Dark },
            order: SlotOrder::Wallpaper,
        };
        let palette = wail::generate(&image, &options);
        Ok(Self { wallpaper, palette })
    }

    /// Writes the palette files to `~/.cache/wail` and sends the escape
    /// sequences to open terminals. Returns one warning per template that was
    /// skipped.
    pub fn write(&self) -> Result<Vec<String>> {
        let out = cache_dir().context("Cannot determine cache directory")?;
        let templates = templates_dir().context("Cannot determine config directory")?;
        let warnings = write_outputs(&self.palette, &self.wallpaper, &out, &templates)?;
        write_terminals(
            Path::new("/dev/pts"),
            current_uid(),
            self.palette.sequences().as_bytes(),
        );
        Ok(warnings)
    }
}

/// Where `colors.json`, `colors`, `sequences` and the rendered templates
/// live. It stays under $HOME even when XDG_CACHE_HOME is set, because the
/// SwayNC stylesheet imports it by a path relative to ~/.config/swaync.
pub fn cache_dir() -> Option<PathBuf> {
    Some(dirs::home_dir()?.join(".cache/wail"))
}

/// The template directory the `wail` stow package installs. install.sh
/// stows into $HOME, so this ignores XDG_CONFIG_HOME.
fn templates_dir() -> Option<PathBuf> {
    Some(dirs::home_dir()?.join(".config/wail/templates"))
}

/// `colors.json` and `{wallpaper}` store the path as text, so it must be
/// absolute and valid UTF-8.
fn resolve_wallpaper(path: &Path) -> Result<PathBuf> {
    let abs = std::path::absolute(path).with_context(|| path.display().to_string())?;
    if abs.to_str().is_none() {
        bail!("{}: wallpaper path is not valid UTF-8", abs.display());
    }
    Ok(abs)
}

fn write_outputs(
    palette: &Palette,
    wallpaper: &Path,
    out: &Path,
    templates: &Path,
) -> Result<Vec<String>> {
    fs::create_dir_all(out).with_context(|| out.display().to_string())?;
    write_atomic(&out.join("colors.json"), &palette.to_json(wallpaper))?;
    write_atomic(&out.join("colors"), &palette.colors_file())?;
    write_atomic(&out.join("sequences"), &palette.sequences())?;

    let entries = match fs::read_dir(templates) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Ok(vec![format!("{}: {e}", templates.display())]),
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    paths.sort();

    let mut warnings = Vec::new();
    for path in paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name.starts_with('.') || !path.is_file() {
            continue;
        }
        let rendered = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                palette
                    .render_template(&text, wallpaper)
                    .map_err(|e| e.to_string())
            });
        match rendered {
            Ok(text) => write_atomic(&out.join(name.as_ref()), &text)?,
            Err(e) => warnings.push(format!("{name}: {e}")),
        }
    }
    Ok(warnings)
}

/// Writes through a temporary file in the same directory so readers never
/// see a partial file.
fn write_atomic(path: &Path, data: &str) -> Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.{}.wraith-tmp", std::process::id()));
    let result = (|| {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data.as_bytes())?;
        f.sync_data()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result.with_context(|| format!("Failed to write {}", path.display()))
}

/// Sends `data` to every terminal in `pts_dir` owned by `uid`. Opens are
/// non-blocking and errors are ignored, so a stalled terminal can't hang the
/// run.
fn write_terminals(pts_dir: &Path, uid: u32, data: &[u8]) {
    let Ok(entries) = fs::read_dir(pts_dir) else {
        return;
    };
    for entry in entries.filter_map(|e| e.ok()) {
        let name = entry.file_name();
        let numeric = name
            .to_str()
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if !numeric || entry.metadata().ok().map(|m| m.uid()) != Some(uid) {
            continue;
        }
        if let Ok(mut f) = OpenOptions::new()
            .write(true)
            .custom_flags(O_NONBLOCK | O_NOCTTY)
            .open(entry.path())
        {
            let _ = f.write_all(data);
        }
    }
}

fn current_uid() -> u32 {
    fs::metadata("/proc/self")
        .map(|m| m.uid())
        .unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;
    use wail::{Palette, Rgb};

    fn sample() -> Palette {
        let mut colors = [Rgb { r: 0, g: 0, b: 0 }; 16];
        for (i, c) in colors.iter_mut().enumerate() {
            let i = i as u8;
            *c = Rgb {
                r: i * 16,
                g: 0,
                b: 255 - i * 16,
            };
        }
        Palette {
            colors,
            background: Rgb {
                r: 0x10,
                g: 0x10,
                b: 0x10,
            },
            foreground: Rgb {
                r: 0xee,
                g: 0xee,
                b: 0xee,
            },
            cursor: Rgb {
                r: 0xee,
                g: 0xee,
                b: 0xee,
            },
        }
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        v.sort();
        v
    }

    const WP: &str = "/walls/forest.png";

    #[test]
    fn writes_pywal_files() {
        let out = TempDir::new().unwrap();
        let tpl = TempDir::new().unwrap();
        let p = sample();
        write_outputs(&p, Path::new(WP), out.path(), tpl.path()).unwrap();
        let read = |n: &str| fs::read_to_string(out.path().join(n)).unwrap();
        assert_eq!(read("colors.json"), p.to_json(Path::new(WP)));
        assert_eq!(read("colors"), p.colors_file());
        assert_eq!(read("sequences"), p.sequences());
    }

    #[test]
    fn colors_json_parses_as_pywal_colors() {
        let json = sample().to_json(Path::new("/w.png"));
        let parsed: crate::theme::PywalColors = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.colors.color0, "#0000ff");
        assert_eq!(parsed.special.background, "#101010");
    }

    #[test]
    fn renders_templates_and_skips_dotfiles_and_dirs() {
        let out = TempDir::new().unwrap();
        let tpl = TempDir::new().unwrap();
        fs::write(tpl.path().join("a.css"), "x {color1.strip} {{}}").unwrap();
        fs::write(tpl.path().join(".hidden"), "{color1}").unwrap();
        fs::create_dir(tpl.path().join("sub")).unwrap();
        let warnings = write_outputs(&sample(), Path::new(WP), out.path(), tpl.path()).unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(
            fs::read_to_string(out.path().join("a.css")).unwrap(),
            "x 1000ef {}"
        );
        assert!(!out.path().join(".hidden").exists());
        assert!(!out.path().join("sub").exists());
    }

    #[test]
    fn bad_placeholder_warns_and_others_still_render() {
        let out = TempDir::new().unwrap();
        let tpl = TempDir::new().unwrap();
        fs::write(tpl.path().join("bad.conf"), "{color1.lighten(0.2)}").unwrap();
        fs::write(tpl.path().join("good.css"), "{color2}").unwrap();
        let w = write_outputs(&sample(), Path::new(WP), out.path(), tpl.path()).unwrap();
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].starts_with("bad.conf"), "{w:?}");
        assert!(out.path().join("good.css").exists());
        assert!(!out.path().join("bad.conf").exists());
    }

    #[test]
    fn missing_template_dir_is_ok() {
        let out = TempDir::new().unwrap();
        let w = write_outputs(
            &sample(),
            Path::new(WP),
            out.path(),
            Path::new("/nonexistent/wraith/templates"),
        )
        .unwrap();
        assert!(w.is_empty());
        assert!(out.path().join("colors.json").exists());
    }

    #[test]
    fn unreadable_template_dir_warns() {
        let out = TempDir::new().unwrap();
        let tpl = TempDir::new().unwrap();
        let not_a_dir = tpl.path().join("templates");
        fs::write(&not_a_dir, "").unwrap();
        let w = write_outputs(&sample(), Path::new(WP), out.path(), &not_a_dir).unwrap();
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].contains("templates"), "{w:?}");
        assert!(out.path().join("colors.json").exists());
    }

    #[test]
    fn repo_templates_render_cleanly() {
        let out = TempDir::new().unwrap();
        let tpl = Path::new(env!("CARGO_MANIFEST_DIR")).join("../wail/.config/wail/templates");
        let w = write_outputs(&sample(), Path::new(WP), out.path(), &tpl).unwrap();
        assert!(w.is_empty(), "{w:?}");
        for name in [
            "colors-hyprland.lua",
            "colors-waybar.css",
            "colors-ghostty.conf",
            "colors-rofi.rasi",
            "colors-swaync.css",
            "colors-gtk4.css",
        ] {
            assert!(out.path().join(name).exists(), "{name}");
        }
    }

    #[test]
    fn atomic_write_leaves_no_temp_files() {
        let out = TempDir::new().unwrap();
        let tpl = TempDir::new().unwrap();
        write_outputs(&sample(), Path::new(WP), out.path(), tpl.path()).unwrap();
        assert_eq!(names(out.path()), ["colors", "colors.json", "sequences"]);
    }

    #[test]
    fn terminals_written_only_when_owned_and_numeric() {
        let dir = TempDir::new().unwrap();
        for n in ["0", "12", "ptmx", "1a"] {
            fs::write(dir.path().join(n), "").unwrap();
        }
        fs::create_dir(dir.path().join("7")).unwrap();
        write_terminals(dir.path(), current_uid(), b"seq");
        for n in ["0", "12"] {
            assert_eq!(fs::read(dir.path().join(n)).unwrap(), b"seq", "{n}");
        }
        for n in ["ptmx", "1a"] {
            assert!(fs::read(dir.path().join(n)).unwrap().is_empty(), "{n}");
        }
    }

    #[test]
    fn terminals_of_other_users_are_skipped() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("3"), "").unwrap();
        write_terminals(dir.path(), current_uid().wrapping_add(1), b"seq");
        assert!(fs::read(dir.path().join("3")).unwrap().is_empty());
    }

    /// install.sh stows into ~/.config and SwayNC imports ~/.cache/wail by a
    /// relative path, so both dirs stay under $HOME whatever XDG says. One
    /// test sets both variables so no other test sees them changed.
    #[test]
    fn dirs_ignore_xdg_overrides() {
        std::env::set_var("XDG_CONFIG_HOME", "/xdg-elsewhere/config");
        std::env::set_var("XDG_CACHE_HOME", "/xdg-elsewhere/cache");
        let home = dirs::home_dir().unwrap();
        let cache = cache_dir();
        let templates = templates_dir();
        std::env::remove_var("XDG_CONFIG_HOME");
        std::env::remove_var("XDG_CACHE_HOME");
        assert_eq!(cache.unwrap(), home.join(".cache/wail"));
        assert_eq!(templates.unwrap(), home.join(".config/wail/templates"));
    }

    #[test]
    fn build_rejects_webp_named_jpg() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("fake.jpg");
        fs::write(&path, b"RIFF\x24\0\0\0WEBPVP8 \x18\0\0\0").unwrap();
        assert!(Generated::build(&path, false).is_err());
    }

    #[test]
    fn relative_wallpaper_is_absolutized() {
        let p: PathBuf = resolve_wallpaper(Path::new("x.png")).unwrap();
        assert!(p.is_absolute());
        assert!(p.ends_with("x.png"));
    }

    #[test]
    fn non_utf8_wallpaper_is_rejected() {
        use std::os::unix::ffi::OsStrExt;
        let p = Path::new(std::ffi::OsStr::from_bytes(b"/w/\xff.png"));
        assert!(resolve_wallpaper(p).is_err());
    }
}

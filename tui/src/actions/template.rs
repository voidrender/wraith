use anyhow::{Context, Result};
use std::path::PathBuf;

struct TemplateMapping {
    source: &'static str,
    target: &'static str,
}

const MAPPINGS: &[TemplateMapping] = &[
    TemplateMapping {
        source: "colors-hyprland.lua",
        target: ".config/hypr/colors.lua",
    },
    TemplateMapping {
        source: "colors-waybar.css",
        target: ".config/waybar/theme.css",
    },
    TemplateMapping {
        source: "colors-ghostty.conf",
        target: ".config/ghostty/theme.ghostty",
    },
    TemplateMapping {
        source: "colors-rofi.rasi",
        target: ".config/rofi/theme.rasi",
    },
    TemplateMapping {
        source: "colors-swaync.css",
        target: ".config/swaync/theme.css",
    },
    TemplateMapping {
        source: "colors-gtk4.css",
        target: ".config/gtk-4.0/gtk.css",
    },
];

pub fn deploy_templates() -> Result<Vec<String>> {
    let cache_dir = dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("wal");
    let home = dirs::home_dir().context("Cannot determine home directory")?;

    let mut deployed = Vec::new();

    for mapping in MAPPINGS {
        let src = cache_dir.join(mapping.source);
        let dst = home.join(mapping.target);

        if src.exists() {
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(&src, &dst).with_context(|| {
                format!("Failed to copy {} -> {}", src.display(), dst.display())
            })?;
            deployed.push(mapping.target.to_string());
        }
    }

    Ok(deployed)
}

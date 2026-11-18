use anyhow::Result;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum App {
    Hyprland,
    Waybar,
    Ghostty,
    SwayNC,
}

impl App {
    pub const ALL: &[App] = &[App::Hyprland, App::Waybar, App::Ghostty, App::SwayNC];

    pub fn name(&self) -> &'static str {
        match self {
            App::Hyprland => "Hyprland",
            App::Waybar => "Waybar",
            App::Ghostty => "Ghostty",
            App::SwayNC => "SwayNC",
        }
    }
}

pub fn reload_app(app: App) -> Result<bool> {
    let status = match app {
        App::Hyprland => Command::new("hyprctl")
            .arg("reload")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status(),
        App::Waybar => Command::new("killall")
            .arg("-SIGUSR2")
            .arg("waybar")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status(),
        App::Ghostty => Command::new("killall")
            .arg("-SIGUSR2")
            .arg("ghostty")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status(),
        App::SwayNC => Command::new("swaync-client")
            .arg("-rs")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status(),
    };

    match status {
        Ok(s) => Ok(s.success()),
        Err(_) => Ok(false),
    }
}

pub fn set_gtk_color_scheme(light_mode: bool) {
    let scheme = if light_mode {
        "prefer-light"
    } else {
        "prefer-dark"
    };
    let _ = Command::new("gsettings")
        .args(["set", "org.gnome.desktop.interface", "color-scheme", scheme])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    let dark_value = if light_mode { "0" } else { "1" };
    let gtk3_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("gtk-3.0");
    let _ = std::fs::create_dir_all(&gtk3_dir);
    let _ = std::fs::write(
        gtk3_dir.join("settings.ini"),
        format!(
            "[Settings]\ngtk-application-prefer-dark-theme={}\n",
            dark_value
        ),
    );
}

pub fn reload_all(light_mode: bool) -> Vec<(App, bool)> {
    set_gtk_color_scheme(light_mode);
    App::ALL
        .iter()
        .map(|&app| (app, reload_app(app).unwrap_or(false)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_name_returns_correct_strings() {
        assert_eq!(App::Hyprland.name(), "Hyprland");
        assert_eq!(App::Waybar.name(), "Waybar");
        assert_eq!(App::Ghostty.name(), "Ghostty");
        assert_eq!(App::SwayNC.name(), "SwayNC");
    }

    #[test]
    fn app_all_has_4_entries_in_order() {
        assert_eq!(App::ALL.len(), 4);
        assert_eq!(App::ALL[0], App::Hyprland);
        assert_eq!(App::ALL[1], App::Waybar);
        assert_eq!(App::ALL[2], App::Ghostty);
        assert_eq!(App::ALL[3], App::SwayNC);
    }
}

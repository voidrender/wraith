use anyhow::Result;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum App {
    Hyprland,
    Waybar,
    Kitty,
    SwayNC,
}

impl App {
    pub const ALL: &[App] = &[App::Hyprland, App::Waybar, App::Kitty, App::SwayNC];

    pub fn name(&self) -> &'static str {
        match self {
            App::Hyprland => "Hyprland",
            App::Waybar => "Waybar",
            App::Kitty => "Kitty",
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
        App::Kitty => Command::new("killall")
            .arg("-SIGUSR1")
            .arg("kitty")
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

pub fn reload_all() -> Vec<(App, bool)> {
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
        assert_eq!(App::Kitty.name(), "Kitty");
        assert_eq!(App::SwayNC.name(), "SwayNC");
    }

    #[test]
    fn app_all_has_4_entries_in_order() {
        assert_eq!(App::ALL.len(), 4);
        assert_eq!(App::ALL[0], App::Hyprland);
        assert_eq!(App::ALL[1], App::Waybar);
        assert_eq!(App::ALL[2], App::Kitty);
        assert_eq!(App::ALL[3], App::SwayNC);
    }
}

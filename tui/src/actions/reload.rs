use anyhow::Result;
use std::process::Command;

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
        App::Hyprland => Command::new("hyprctl").arg("reload").status(),
        App::Waybar => Command::new("killall")
            .arg("-SIGUSR2")
            .arg("waybar")
            .status(),
        App::Kitty => Command::new("killall")
            .arg("-SIGUSR1")
            .arg("kitty")
            .status(),
        App::SwayNC => Command::new("swaync-client").arg("-rs").status(),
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

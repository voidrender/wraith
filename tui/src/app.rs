use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::prelude::*;
use std::io::stdout;
use std::path::PathBuf;

use crate::actions::{pywal, reload, template, wallpaper};
use crate::config::Config;
use crate::theme::{PywalColors, TuiTheme};
use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tab {
    Wallpaper,
    Theme,
    Reload,
    Settings,
}

impl Tab {
    pub const ALL: &[Tab] = &[Tab::Wallpaper, Tab::Theme, Tab::Reload, Tab::Settings];

    pub fn title(&self) -> &'static str {
        match self {
            Tab::Wallpaper => "Wallpaper",
            Tab::Theme => "Theme",
            Tab::Reload => "Reload",
            Tab::Settings => "Settings",
        }
    }

    pub fn index(&self) -> usize {
        match self {
            Tab::Wallpaper => 0,
            Tab::Theme => 1,
            Tab::Reload => 2,
            Tab::Settings => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SettingsField {
    WallpaperDir,
    TransitionType,
    TransitionDuration,
    TransitionFps,
    TransitionPos,
}

impl SettingsField {
    pub const ALL: &[SettingsField] = &[
        SettingsField::WallpaperDir,
        SettingsField::TransitionType,
        SettingsField::TransitionDuration,
        SettingsField::TransitionFps,
        SettingsField::TransitionPos,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SettingsField::WallpaperDir => "Wallpaper Dir",
            SettingsField::TransitionType => "Transition Type",
            SettingsField::TransitionDuration => "Transition Duration",
            SettingsField::TransitionFps => "Transition FPS",
            SettingsField::TransitionPos => "Transition Position",
        }
    }
}

pub struct AppState {
    pub config: Config,
    pub tab: Tab,
    pub running: bool,
    pub status: String,
    pub tui_theme: TuiTheme,
    pub pywal_colors: Option<PywalColors>,

    // Wallpaper tab
    pub wallpapers: Vec<PathBuf>,
    pub wallpaper_index: usize,

    // Theme tab
    pub light_mode: bool,

    // Reload tab
    pub reload_index: usize,
    pub reload_results: Vec<(reload::App, Option<bool>)>,

    // Settings tab
    pub settings_index: usize,
    pub editing_setting: bool,
    pub edit_buffer: String,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        let wallpapers = wallpaper::scan_wallpapers(&config).unwrap_or_default();
        let pywal_colors = PywalColors::load().ok();
        let tui_theme = pywal_colors
            .as_ref()
            .map(TuiTheme::from_pywal)
            .unwrap_or_else(TuiTheme::default_fallback);
        let light_mode = config.light_mode;

        let current = wallpaper::current_wallpaper();
        let wallpaper_index = current
            .as_ref()
            .and_then(|c| wallpapers.iter().position(|w| w == c))
            .unwrap_or(0);

        let reload_results = reload::App::ALL
            .iter()
            .map(|&app| (app, None))
            .collect();

        Self {
            config,
            tab: Tab::Wallpaper,
            running: true,
            status: "Ready".into(),
            tui_theme,
            pywal_colors,
            wallpapers,
            wallpaper_index,
            light_mode,
            reload_index: 0,
            reload_results,
            settings_index: 0,
            editing_setting: false,
            edit_buffer: String::new(),
        }
    }

    pub fn next_tab(&mut self) {
        let idx = (self.tab.index() + 1) % Tab::ALL.len();
        self.tab = Tab::ALL[idx];
    }

    fn apply_wallpaper(&mut self) {
        if self.wallpapers.is_empty() {
            self.status = "No wallpapers found".into();
            return;
        }

        let path = self.wallpapers[self.wallpaper_index].clone();
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        if let Err(e) = wallpaper::set_wallpaper(&path, &self.config) {
            self.status = format!("swww failed: {}", e);
            return;
        }

        if let Err(e) = pywal::generate_colors(&path, self.light_mode) {
            self.status = format!("pywal failed: {}", e);
            return;
        }

        match template::deploy_templates() {
            Ok(_) => {}
            Err(e) => {
                self.status = format!("Template deploy failed: {}", e);
                return;
            }
        }

        let results = reload::reload_all();
        self.reload_results = results.iter().map(|(a, ok)| (*a, Some(*ok))).collect();

        // Refresh TUI theme from new pywal colors
        if let Ok(colors) = PywalColors::load() {
            self.tui_theme = TuiTheme::from_pywal(&colors);
            self.pywal_colors = Some(colors);
        }

        self.status = format!("Applied {}", name);
    }

    fn handle_wallpaper_key(&mut self, key: KeyCode) {
        let len = self.wallpapers.len();
        if len == 0 {
            return;
        }
        match key {
            KeyCode::Char('j') | KeyCode::Down => {
                self.wallpaper_index = (self.wallpaper_index + 1) % len;
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.wallpaper_index = if self.wallpaper_index == 0 {
                    len - 1
                } else {
                    self.wallpaper_index - 1
                };
            }
            KeyCode::Enter => self.apply_wallpaper(),
            _ => {}
        }
    }

    fn handle_theme_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('l') | KeyCode::Enter => {
                self.light_mode = !self.light_mode;
                self.config.light_mode = self.light_mode;
                let _ = self.config.save();
                self.status = format!(
                    "Mode: {}",
                    if self.light_mode { "light" } else { "dark" }
                );
            }
            KeyCode::Char('r') => {
                if let Some(current) = wallpaper::current_wallpaper() {
                    if let Err(e) = pywal::generate_colors(&current, self.light_mode) {
                        self.status = format!("Regenerate failed: {}", e);
                        return;
                    }
                    let _ = template::deploy_templates();
                    reload::reload_all();
                    if let Ok(colors) = PywalColors::load() {
                        self.tui_theme = TuiTheme::from_pywal(&colors);
                        self.pywal_colors = Some(colors);
                    }
                    self.status = "Colors regenerated".into();
                }
            }
            _ => {}
        }
    }

    fn handle_reload_key(&mut self, key: KeyCode) {
        let len = reload::App::ALL.len();
        match key {
            KeyCode::Char('j') | KeyCode::Down => {
                self.reload_index = (self.reload_index + 1) % len;
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.reload_index = if self.reload_index == 0 {
                    len - 1
                } else {
                    self.reload_index - 1
                };
            }
            KeyCode::Enter => {
                let app = reload::App::ALL[self.reload_index];
                let ok = reload::reload_app(app).unwrap_or(false);
                self.reload_results[self.reload_index] = (app, Some(ok));
                self.status = format!(
                    "{} ... {}",
                    app.name(),
                    if ok { "reloaded" } else { "FAILED" }
                );
            }
            KeyCode::Char('a') => {
                let results = reload::reload_all();
                self.reload_results = results.iter().map(|(a, ok)| (*a, Some(*ok))).collect();
                self.status = "All apps reloaded".into();
            }
            _ => {}
        }
    }

    fn handle_settings_key(&mut self, key: KeyCode) {
        let len = SettingsField::ALL.len();

        if self.editing_setting {
            match key {
                KeyCode::Enter => {
                    self.apply_setting_edit();
                    self.editing_setting = false;
                }
                KeyCode::Esc => {
                    self.editing_setting = false;
                }
                KeyCode::Backspace => {
                    self.edit_buffer.pop();
                }
                KeyCode::Char(c) => {
                    self.edit_buffer.push(c);
                }
                _ => {}
            }
            return;
        }

        match key {
            KeyCode::Char('j') | KeyCode::Down => {
                self.settings_index = (self.settings_index + 1) % len;
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.settings_index = if self.settings_index == 0 {
                    len - 1
                } else {
                    self.settings_index - 1
                };
            }
            KeyCode::Enter => {
                self.edit_buffer = self.current_setting_value();
                self.editing_setting = true;
            }
            _ => {}
        }
    }

    fn current_setting_value(&self) -> String {
        match SettingsField::ALL[self.settings_index] {
            SettingsField::WallpaperDir => self.config.wallpaper_dir.clone(),
            SettingsField::TransitionType => self.config.swww.transition_type.clone(),
            SettingsField::TransitionDuration => self.config.swww.transition_duration.to_string(),
            SettingsField::TransitionFps => self.config.swww.transition_fps.to_string(),
            SettingsField::TransitionPos => self.config.swww.transition_pos.clone(),
        }
    }

    fn apply_setting_edit(&mut self) {
        let val = self.edit_buffer.clone();
        match SettingsField::ALL[self.settings_index] {
            SettingsField::WallpaperDir => {
                self.config.wallpaper_dir = val;
                self.wallpapers = wallpaper::scan_wallpapers(&self.config).unwrap_or_default();
                self.wallpaper_index = 0;
            }
            SettingsField::TransitionType => self.config.swww.transition_type = val,
            SettingsField::TransitionDuration => {
                if let Ok(v) = val.parse() {
                    self.config.swww.transition_duration = v;
                }
            }
            SettingsField::TransitionFps => {
                if let Ok(v) = val.parse() {
                    self.config.swww.transition_fps = v;
                }
            }
            SettingsField::TransitionPos => self.config.swww.transition_pos = val,
        }
        let _ = self.config.save();
        self.status = "Settings saved".into();
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        // Global keys (unless editing)
        if !self.editing_setting {
            match key {
                KeyCode::Char('q') | KeyCode::Esc => {
                    self.running = false;
                    return;
                }
                KeyCode::Tab => {
                    self.next_tab();
                    return;
                }
                KeyCode::Char('1') => {
                    self.tab = Tab::Wallpaper;
                    return;
                }
                KeyCode::Char('2') => {
                    self.tab = Tab::Theme;
                    return;
                }
                KeyCode::Char('3') => {
                    self.tab = Tab::Reload;
                    return;
                }
                KeyCode::Char('4') => {
                    self.tab = Tab::Settings;
                    return;
                }
                _ => {}
            }
        }

        match self.tab {
            Tab::Wallpaper => self.handle_wallpaper_key(key),
            Tab::Theme => self.handle_theme_key(key),
            Tab::Reload => self.handle_reload_key(key),
            Tab::Settings => self.handle_settings_key(key),
        }
    }
}

pub fn run(config: Config) -> Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;
    let mut state = AppState::new(config);

    while state.running {
        terminal.draw(|frame| ui::render(frame, &state))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    state.handle_key(key.code);
                }
            }
        }
    }

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}

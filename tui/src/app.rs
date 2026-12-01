use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::prelude::*;
use std::io::stdout;
use std::path::PathBuf;

use rand::Rng;

use crate::actions::{cursor, palette, reload, systemd, template, wallpaper};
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
    RandomInterval,
    TransitionType,
    TransitionDuration,
    TransitionFps,
    TransitionPos,
    CursorTheme,
    CursorSize,
}

impl SettingsField {
    pub const ALL: &[SettingsField] = &[
        SettingsField::WallpaperDir,
        SettingsField::RandomInterval,
        SettingsField::TransitionType,
        SettingsField::TransitionDuration,
        SettingsField::TransitionFps,
        SettingsField::TransitionPos,
        SettingsField::CursorTheme,
        SettingsField::CursorSize,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SettingsField::WallpaperDir => "Wallpaper Dir",
            SettingsField::RandomInterval => "Random Interval (min)",
            SettingsField::TransitionType => "Transition Type",
            SettingsField::TransitionDuration => "Transition Duration",
            SettingsField::TransitionFps => "Transition FPS",
            SettingsField::TransitionPos => "Transition Position",
            SettingsField::CursorTheme => "Cursor Theme",
            SettingsField::CursorSize => "Cursor Size",
        }
    }

    /// Fields whose value is picked from a known set rather than typed freely,
    /// so h/l can step through the options in place.
    pub fn is_cyclable(&self) -> bool {
        matches!(self, SettingsField::CursorTheme)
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
    pub filtering: bool,
    pub filter_text: String,
    pub pre_filter_index: usize,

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

        let reload_results = reload::App::ALL.iter().map(|&app| (app, None)).collect();

        Self {
            config,
            tab: Tab::Wallpaper,
            running: true,
            status: "Ready".into(),
            tui_theme,
            pywal_colors,
            wallpapers,
            wallpaper_index,
            filtering: false,
            filter_text: String::new(),
            pre_filter_index: 0,
            light_mode,
            reload_index: 0,
            reload_results,
            settings_index: 0,
            editing_setting: false,
            edit_buffer: String::new(),
        }
    }

    #[cfg(test)]
    pub fn test_state() -> Self {
        use std::path::PathBuf;

        // Key handlers persist settings, and Config::save() targets the real
        // ~/.config/wraith/config.toml. Redirect it before any test can run.
        static REDIRECT_CONFIG: std::sync::Once = std::sync::Once::new();
        REDIRECT_CONFIG.call_once(|| {
            std::env::set_var(
                "WRAITH_CONFIG",
                std::env::temp_dir().join("wraith-test-config.toml"),
            );
        });

        let config = Config::default();
        let reload_results = reload::App::ALL.iter().map(|&app| (app, None)).collect();
        Self {
            config,
            tab: Tab::Wallpaper,
            running: true,
            status: "Ready".into(),
            tui_theme: TuiTheme::default_fallback(),
            pywal_colors: None,
            wallpapers: vec![
                PathBuf::from("/tmp/a.png"),
                PathBuf::from("/tmp/b.png"),
                PathBuf::from("/tmp/c.png"),
            ],
            wallpaper_index: 0,
            filtering: false,
            filter_text: String::new(),
            pre_filter_index: 0,
            light_mode: false,
            reload_index: 0,
            reload_results,
            settings_index: 0,
            editing_setting: false,
            edit_buffer: String::new(),
        }
    }

    pub fn filtered_indices(&self) -> Vec<usize> {
        if self.filter_text.is_empty() {
            return (0..self.wallpapers.len()).collect();
        }
        let query = self.filter_text.to_lowercase();
        self.wallpapers
            .iter()
            .enumerate()
            .filter(|(_, path)| {
                path.file_name()
                    .map(|n| n.to_string_lossy().to_lowercase().contains(&query))
                    .unwrap_or(false)
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn snap_to_filtered(&mut self) {
        let indices = self.filtered_indices();
        if indices.is_empty() {
            return;
        }
        if !indices.contains(&self.wallpaper_index) {
            self.wallpaper_index = indices[0];
        }
    }

    fn move_in_filtered(&mut self, delta: isize) {
        let indices = self.filtered_indices();
        if indices.is_empty() {
            return;
        }
        let pos = indices
            .iter()
            .position(|&i| i == self.wallpaper_index)
            .unwrap_or(0);
        let len = indices.len() as isize;
        let new_pos = ((pos as isize + delta) % len + len) % len;
        self.wallpaper_index = indices[new_pos as usize];
    }

    pub fn next_tab(&mut self) {
        let idx = (self.tab.index() + 1) % Tab::ALL.len();
        self.tab = Tab::ALL[idx];
    }

    pub fn prev_tab(&mut self) {
        let len = Tab::ALL.len();
        let idx = (self.tab.index() + len - 1) % len;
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

        let generated = match palette::Generated::build(&path, self.light_mode) {
            Ok(g) => g,
            Err(e) => {
                self.status = format!("Color generation failed: {}", e);
                return;
            }
        };

        if let Err(e) = wallpaper::set_wallpaper(&path, &self.config) {
            self.status = format!("awww failed: {}", e);
            return;
        }

        let skipped = match generated.write() {
            Ok(skipped) => skipped,
            Err(e) => {
                self.status = format!("Color generation failed: {}", e);
                return;
            }
        };

        match template::deploy_templates() {
            Ok(_) => {}
            Err(e) => {
                self.status = format!("Template deploy failed: {}", e);
                return;
            }
        }

        let results = reload::reload_all(self.light_mode);
        self.reload_results = results.iter().map(|(a, ok)| (*a, Some(*ok))).collect();

        // Refresh TUI theme from new pywal colors
        if let Ok(colors) = PywalColors::load() {
            self.tui_theme = TuiTheme::from_pywal(&colors);
            self.pywal_colors = Some(colors);
        }

        self.status = if skipped.is_empty() {
            format!("Applied {}", name)
        } else {
            format!("Applied {} (skipped: {})", name, skipped.join(", "))
        };
    }

    fn handle_wallpaper_key(&mut self, key: KeyCode) {
        let len = self.wallpapers.len();
        if len == 0 {
            return;
        }

        if self.filtering {
            match key {
                KeyCode::Char(c) => {
                    self.filter_text.push(c);
                    self.snap_to_filtered();
                }
                KeyCode::Backspace => {
                    self.filter_text.pop();
                    self.snap_to_filtered();
                }
                KeyCode::Esc => {
                    self.filtering = false;
                    self.wallpaper_index = self.pre_filter_index;
                    self.filter_text.clear();
                }
                KeyCode::Enter => {
                    // Commit the filter: keep filter_text, exit typing mode
                    self.filtering = false;
                }
                KeyCode::Down => self.move_in_filtered(1),
                KeyCode::Up => self.move_in_filtered(-1),
                _ => {}
            }
            return;
        }

        // Committed filter: navigate filtered results with j/k
        if !self.filter_text.is_empty() {
            match key {
                KeyCode::Char('j') | KeyCode::Down => self.move_in_filtered(1),
                KeyCode::Char('k') | KeyCode::Up => self.move_in_filtered(-1),
                KeyCode::Esc => {
                    self.wallpaper_index = self.pre_filter_index;
                    self.filter_text.clear();
                }
                KeyCode::Char('/') => {
                    self.filtering = true;
                }
                KeyCode::Char('r') => {
                    let indices = self.filtered_indices();
                    if !indices.is_empty() {
                        let pick = if indices.len() == 1 {
                            indices[0]
                        } else {
                            let mut idx = indices[rand::rng().random_range(0..indices.len())];
                            while idx == self.wallpaper_index {
                                idx = indices[rand::rng().random_range(0..indices.len())];
                            }
                            idx
                        };
                        self.wallpaper_index = pick;
                        self.apply_wallpaper();
                    }
                }
                KeyCode::Enter => self.apply_wallpaper(),
                _ => {}
            }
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
            KeyCode::Char('/') => {
                self.filtering = true;
                self.filter_text.clear();
                self.pre_filter_index = self.wallpaper_index;
            }
            KeyCode::Char('r') => {
                if len > 1 {
                    let mut idx = rand::rng().random_range(0..len);
                    while idx == self.wallpaper_index {
                        idx = rand::rng().random_range(0..len);
                    }
                    self.wallpaper_index = idx;
                }
                self.apply_wallpaper();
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
                self.status = format!("Mode: {}", if self.light_mode { "light" } else { "dark" });
            }
            KeyCode::Char('r') => {
                if let Some(current) = wallpaper::current_wallpaper() {
                    let generated = palette::Generated::build(&current, self.light_mode);
                    let skipped = match generated.and_then(|g| g.write()) {
                        Ok(skipped) => skipped,
                        Err(e) => {
                            self.status = format!("Regenerate failed: {}", e);
                            return;
                        }
                    };
                    let _ = template::deploy_templates();
                    reload::reload_all(self.light_mode);
                    if let Ok(colors) = PywalColors::load() {
                        self.tui_theme = TuiTheme::from_pywal(&colors);
                        self.pywal_colors = Some(colors);
                    }
                    self.status = if skipped.is_empty() {
                        "Colors regenerated".into()
                    } else {
                        format!("Colors regenerated (skipped: {})", skipped.join(", "))
                    };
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
                let results = reload::reload_all(self.light_mode);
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
            KeyCode::Char('l') | KeyCode::Right => self.cycle_setting(1),
            KeyCode::Char('h') | KeyCode::Left => self.cycle_setting(-1),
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
            SettingsField::RandomInterval => {
                if self.config.random_interval == 0 {
                    "0".into()
                } else {
                    self.config.random_interval.to_string()
                }
            }
            SettingsField::TransitionType => self.config.awww.transition_type.clone(),
            SettingsField::TransitionDuration => self.config.awww.transition_duration.to_string(),
            SettingsField::TransitionFps => self.config.awww.transition_fps.to_string(),
            SettingsField::TransitionPos => self.config.awww.transition_pos.clone(),
            SettingsField::CursorTheme => self.config.cursor.theme.clone(),
            SettingsField::CursorSize => self.config.cursor.size.to_string(),
        }
    }

    /// Steps the selected cyclable field to its next/previous option and
    /// applies it immediately, so h/l previews cursors live.
    fn cycle_setting(&mut self, delta: isize) {
        if SettingsField::ALL[self.settings_index] != SettingsField::CursorTheme {
            return;
        }
        match cursor::cycle_theme(&self.config.cursor.theme, delta) {
            Some(theme) => {
                self.config.cursor.theme = theme;
                self.apply_cursor();
            }
            None => self.status = "No cursor themes installed".into(),
        }
    }

    /// Writes the cursor config to disk and to the running session, reporting
    /// either outcome in the status line.
    fn apply_cursor(&mut self) {
        if let Err(e) = cursor::apply(&self.config.cursor) {
            self.status = format!("Cursor failed: {}", e);
            return;
        }
        let _ = self.config.save();
        self.status = format!(
            "Cursor: {} @ {}px",
            self.config.cursor.theme, self.config.cursor.size
        );
    }

    fn apply_setting_edit(&mut self) {
        let val = self.edit_buffer.clone();
        match SettingsField::ALL[self.settings_index] {
            SettingsField::WallpaperDir => {
                self.config.wallpaper_dir = val;
                self.wallpapers = wallpaper::scan_wallpapers(&self.config).unwrap_or_default();
                self.wallpaper_index = 0;
            }
            SettingsField::RandomInterval => {
                if let Ok(v) = val.parse::<u64>() {
                    self.config.random_interval = v;
                    if let Err(e) = systemd::sync_timer(v) {
                        self.status = format!("Timer update failed: {}", e);
                        return;
                    }
                    self.status = if v == 0 {
                        "Wallpaper rotation disabled".into()
                    } else {
                        format!("Wallpaper rotation: every {}m", v)
                    };
                }
            }
            SettingsField::TransitionType => self.config.awww.transition_type = val,
            SettingsField::TransitionDuration => {
                if let Ok(v) = val.parse() {
                    self.config.awww.transition_duration = v;
                }
            }
            SettingsField::TransitionFps => {
                if let Ok(v) = val.parse() {
                    self.config.awww.transition_fps = v;
                }
            }
            SettingsField::TransitionPos => self.config.awww.transition_pos = val,
            SettingsField::CursorTheme => {
                if !cursor::theme_installed(&val) {
                    self.status = format!("No cursor theme named '{}'", val);
                    return;
                }
                self.config.cursor.theme = val;
                self.apply_cursor();
                return;
            }
            SettingsField::CursorSize => {
                match val.parse::<u32>() {
                    Ok(v) if (8..=128).contains(&v) => self.config.cursor.size = v,
                    _ => {
                        self.status = "Cursor size must be 8-128".into();
                        return;
                    }
                }
                self.apply_cursor();
                return;
            }
        }
        let _ = self.config.save();
        self.status = "Settings saved".into();
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        // Global keys (unless editing or typing a filter)
        if !self.editing_setting && !self.filtering {
            match key {
                KeyCode::Char('q') => {
                    self.running = false;
                    return;
                }
                KeyCode::Esc if self.filter_text.is_empty() => {
                    self.running = false;
                    return;
                }
                KeyCode::Tab => {
                    self.next_tab();
                    return;
                }
                KeyCode::BackTab => {
                    self.prev_tab();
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

#[cfg(test)]
mod tests {
    use super::*;

    // --- Tab enum ---

    #[test]
    fn tab_titles() {
        assert_eq!(Tab::Wallpaper.title(), "Wallpaper");
        assert_eq!(Tab::Theme.title(), "Theme");
        assert_eq!(Tab::Reload.title(), "Reload");
        assert_eq!(Tab::Settings.title(), "Settings");
    }

    #[test]
    fn tab_indices() {
        assert_eq!(Tab::Wallpaper.index(), 0);
        assert_eq!(Tab::Theme.index(), 1);
        assert_eq!(Tab::Reload.index(), 2);
        assert_eq!(Tab::Settings.index(), 3);
    }

    #[test]
    fn tab_all_length() {
        assert_eq!(Tab::ALL.len(), 4);
    }

    // --- SettingsField enum ---

    #[test]
    fn settings_field_labels() {
        assert_eq!(SettingsField::WallpaperDir.label(), "Wallpaper Dir");
        assert_eq!(SettingsField::TransitionType.label(), "Transition Type");
        assert_eq!(
            SettingsField::TransitionDuration.label(),
            "Transition Duration"
        );
        assert_eq!(SettingsField::TransitionFps.label(), "Transition FPS");
        assert_eq!(SettingsField::TransitionPos.label(), "Transition Position");
        assert_eq!(SettingsField::CursorTheme.label(), "Cursor Theme");
        assert_eq!(SettingsField::CursorSize.label(), "Cursor Size");
    }

    #[test]
    fn settings_field_all_length() {
        assert_eq!(SettingsField::ALL.len(), 8);
    }

    #[test]
    fn only_cursor_theme_is_cyclable() {
        let cyclable: Vec<_> = SettingsField::ALL
            .iter()
            .filter(|f| f.is_cyclable())
            .collect();
        assert_eq!(cyclable, vec![&SettingsField::CursorTheme]);
    }

    #[test]
    fn cursor_size_rejects_out_of_range() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        state.settings_index = SettingsField::ALL
            .iter()
            .position(|f| *f == SettingsField::CursorSize)
            .unwrap();
        state.edit_buffer = "500".into();
        state.editing_setting = true;
        state.handle_key(KeyCode::Enter);
        assert_eq!(state.config.cursor.size, 24);
        assert_eq!(state.status, "Cursor size must be 8-128");
    }

    #[test]
    fn cursor_size_rejects_non_numeric() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        state.settings_index = SettingsField::ALL
            .iter()
            .position(|f| *f == SettingsField::CursorSize)
            .unwrap();
        state.edit_buffer = "big".into();
        state.editing_setting = true;
        state.handle_key(KeyCode::Enter);
        assert_eq!(state.config.cursor.size, 24);
    }

    #[test]
    fn cursor_theme_rejects_uninstalled() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        state.settings_index = SettingsField::ALL
            .iter()
            .position(|f| *f == SettingsField::CursorTheme)
            .unwrap();
        state.edit_buffer = "Not-A-Real-Cursor-Theme".into();
        state.editing_setting = true;
        state.handle_key(KeyCode::Enter);
        assert_eq!(state.config.cursor.theme, "Bibata-Modern-Ice");
        assert!(state.status.contains("No cursor theme named"));
    }

    // --- next_tab ---

    #[test]
    fn next_tab_cycles_through_all_and_wraps() {
        let mut state = AppState::test_state();
        assert_eq!(state.tab, Tab::Wallpaper);
        state.next_tab();
        assert_eq!(state.tab, Tab::Theme);
        state.next_tab();
        assert_eq!(state.tab, Tab::Reload);
        state.next_tab();
        assert_eq!(state.tab, Tab::Settings);
        state.next_tab();
        assert_eq!(state.tab, Tab::Wallpaper);
    }

    // --- Global key handling ---

    #[test]
    fn key_q_quits() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Char('q'));
        assert!(!state.running);
    }

    #[test]
    fn key_esc_quits_when_not_editing() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Esc);
        assert!(!state.running);
    }

    #[test]
    fn key_tab_advances() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Tab);
        assert_eq!(state.tab, Tab::Theme);
    }

    #[test]
    fn key_backtab_goes_back() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Tab);
        assert_eq!(state.tab, Tab::Theme);
        state.handle_key(KeyCode::BackTab);
        assert_eq!(state.tab, Tab::Wallpaper);
    }

    #[test]
    fn key_backtab_wraps_to_last() {
        let mut state = AppState::test_state();
        assert_eq!(state.tab, Tab::Wallpaper);
        state.handle_key(KeyCode::BackTab);
        assert_eq!(state.tab, Tab::Settings);
    }

    #[test]
    fn key_number_selects_tab() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Char('3'));
        assert_eq!(state.tab, Tab::Reload);
        state.handle_key(KeyCode::Char('1'));
        assert_eq!(state.tab, Tab::Wallpaper);
        state.handle_key(KeyCode::Char('4'));
        assert_eq!(state.tab, Tab::Settings);
        state.handle_key(KeyCode::Char('2'));
        assert_eq!(state.tab, Tab::Theme);
    }

    // --- Wallpaper navigation ---

    #[test]
    fn wallpaper_j_moves_down() {
        let mut state = AppState::test_state();
        assert_eq!(state.wallpaper_index, 0);
        state.handle_key(KeyCode::Char('j'));
        assert_eq!(state.wallpaper_index, 1);
    }

    #[test]
    fn wallpaper_k_wraps_up() {
        let mut state = AppState::test_state();
        assert_eq!(state.wallpaper_index, 0);
        state.handle_key(KeyCode::Char('k'));
        assert_eq!(state.wallpaper_index, 2); // wraps to last
    }

    #[test]
    fn wallpaper_j_wraps_down() {
        let mut state = AppState::test_state();
        state.wallpaper_index = 2;
        state.handle_key(KeyCode::Char('j'));
        assert_eq!(state.wallpaper_index, 0);
    }

    #[test]
    fn wallpaper_empty_list_no_panic() {
        let mut state = AppState::test_state();
        state.wallpapers.clear();
        state.handle_key(KeyCode::Char('j'));
        state.handle_key(KeyCode::Char('k'));
        // No panic is the assertion
    }

    // --- Settings navigation and editing ---

    #[test]
    fn settings_j_k_navigate() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        state.handle_key(KeyCode::Char('j'));
        assert_eq!(state.settings_index, 1);
        state.handle_key(KeyCode::Char('k'));
        assert_eq!(state.settings_index, 0);
    }

    #[test]
    fn settings_enter_starts_editing() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        state.handle_key(KeyCode::Enter);
        assert!(state.editing_setting);
        assert_eq!(state.edit_buffer, state.config.wallpaper_dir);
    }

    #[test]
    fn settings_typing_and_backspace() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        state.handle_key(KeyCode::Enter); // start editing
        state.handle_key(KeyCode::Char('X'));
        assert!(state.edit_buffer.ends_with('X'));
        state.handle_key(KeyCode::Backspace);
        assert!(!state.edit_buffer.ends_with('X'));
    }

    #[test]
    fn settings_esc_cancels_edit_doesnt_quit() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        state.handle_key(KeyCode::Enter); // start editing
        assert!(state.editing_setting);
        state.handle_key(KeyCode::Esc);
        assert!(!state.editing_setting);
        assert!(state.running); // didn't quit
    }

    // --- Theme ---

    #[test]
    fn theme_l_toggles_light_mode() {
        let mut state = AppState::test_state();
        state.tab = Tab::Theme;
        assert!(!state.light_mode);
        state.handle_key(KeyCode::Char('l'));
        assert!(state.light_mode);
        assert!(state.config.light_mode);
        state.handle_key(KeyCode::Char('l'));
        assert!(!state.light_mode);
    }

    // --- Reload navigation ---

    #[test]
    fn reload_j_k_navigate() {
        let mut state = AppState::test_state();
        state.tab = Tab::Reload;
        state.handle_key(KeyCode::Char('j'));
        assert_eq!(state.reload_index, 1);
        state.handle_key(KeyCode::Char('k'));
        assert_eq!(state.reload_index, 0);
    }

    // --- Wallpaper filter ---

    #[test]
    fn filter_slash_activates() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Char('/'));
        assert!(state.filtering);
        assert!(state.filter_text.is_empty());
        assert_eq!(state.pre_filter_index, 0);
    }

    #[test]
    fn filter_typing_appends() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Char('/'));
        state.handle_key(KeyCode::Char('a'));
        assert_eq!(state.filter_text, "a");
        state.handle_key(KeyCode::Char('b'));
        assert_eq!(state.filter_text, "ab");
    }

    #[test]
    fn filter_backspace_removes() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Char('/'));
        state.handle_key(KeyCode::Char('x'));
        state.handle_key(KeyCode::Char('y'));
        assert_eq!(state.filter_text, "xy");
        state.handle_key(KeyCode::Backspace);
        assert_eq!(state.filter_text, "x");
    }

    #[test]
    fn filter_esc_restores_index() {
        let mut state = AppState::test_state();
        state.wallpaper_index = 2;
        state.handle_key(KeyCode::Char('/'));
        assert_eq!(state.pre_filter_index, 2);
        state.handle_key(KeyCode::Char('a'));
        // index snaps to first match (a.png = index 0)
        assert_eq!(state.wallpaper_index, 0);
        state.handle_key(KeyCode::Esc);
        assert!(!state.filtering);
        assert_eq!(state.wallpaper_index, 2);
    }

    #[test]
    fn filter_enter_commits_filter() {
        let mut state = AppState::test_state();
        state.wallpaper_index = 1;
        state.handle_key(KeyCode::Char('/'));
        state.handle_key(KeyCode::Char('a'));
        // snaps to 0 (a.png)
        assert_eq!(state.wallpaper_index, 0);
        state.handle_key(KeyCode::Enter);
        assert!(!state.filtering);
        assert_eq!(state.wallpaper_index, 0);
        // filter_text is preserved after commit
        assert_eq!(state.filter_text, "a");
    }

    #[test]
    fn filter_q_does_not_quit() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Char('/'));
        state.handle_key(KeyCode::Char('q'));
        assert!(state.running);
        assert_eq!(state.filter_text, "q");
    }

    #[test]
    fn filtered_indices_all_when_empty_filter() {
        let state = AppState::test_state();
        assert_eq!(state.filtered_indices(), vec![0, 1, 2]);
    }

    #[test]
    fn filtered_indices_case_insensitive() {
        let mut state = AppState::test_state();
        state.filter_text = "A".into();
        assert_eq!(state.filtered_indices(), vec![0]); // a.png
    }

    #[test]
    fn filtered_indices_no_match() {
        let mut state = AppState::test_state();
        state.filter_text = "zzz".into();
        assert!(state.filtered_indices().is_empty());
    }

    #[test]
    fn filter_navigation_wraps() {
        let mut state = AppState::test_state();
        // wallpapers: a.png, b.png, c.png
        state.handle_key(KeyCode::Char('/'));
        // all visible, at index 0
        state.handle_key(KeyCode::Down);
        assert_eq!(state.wallpaper_index, 1);
        state.handle_key(KeyCode::Down);
        assert_eq!(state.wallpaper_index, 2);
        state.handle_key(KeyCode::Down);
        assert_eq!(state.wallpaper_index, 0); // wrapped
        state.handle_key(KeyCode::Up);
        assert_eq!(state.wallpaper_index, 2); // wrapped back
    }

    // --- Committed filter ---

    #[test]
    fn committed_filter_jk_navigates_filtered() {
        let mut state = AppState::test_state();
        // wallpapers: a.png, b.png, c.png
        state.handle_key(KeyCode::Char('/'));
        // empty filter = all visible; commit it to enter committed state
        state.handle_key(KeyCode::Enter);
        assert!(!state.filtering);
        // filter_text is empty so this falls through to normal mode
        // Now test with actual filter text
        state.handle_key(KeyCode::Char('/'));
        state.handle_key(KeyCode::Char('a'));
        state.handle_key(KeyCode::Enter);
        // committed: only a.png visible, j/k should stay on it
        assert_eq!(state.wallpaper_index, 0);
        state.handle_key(KeyCode::Char('j'));
        assert_eq!(state.wallpaper_index, 0); // only one match, wraps
    }

    #[test]
    fn committed_filter_esc_clears_filter() {
        let mut state = AppState::test_state();
        state.wallpaper_index = 2;
        state.handle_key(KeyCode::Char('/'));
        state.handle_key(KeyCode::Char('a'));
        assert_eq!(state.wallpaper_index, 0);
        state.handle_key(KeyCode::Enter); // commit
        assert_eq!(state.filter_text, "a");
        state.handle_key(KeyCode::Esc); // clear filter
        assert!(state.filter_text.is_empty());
        assert_eq!(state.wallpaper_index, 2); // restored
    }

    #[test]
    fn committed_filter_slash_re_enters_typing() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Char('/'));
        state.handle_key(KeyCode::Char('b'));
        state.handle_key(KeyCode::Enter); // commit
        assert!(!state.filtering);
        assert_eq!(state.filter_text, "b");
        state.handle_key(KeyCode::Char('/')); // re-enter typing
        assert!(state.filtering);
        assert_eq!(state.filter_text, "b"); // text preserved
    }

    #[test]
    fn committed_filter_q_quits() {
        let mut state = AppState::test_state();
        state.handle_key(KeyCode::Char('/'));
        state.handle_key(KeyCode::Char('a'));
        state.handle_key(KeyCode::Enter); // commit
        state.handle_key(KeyCode::Char('q'));
        assert!(!state.running);
    }
}

mod layout;
mod reload_tab;
mod settings_tab;
mod theme_tab;
mod wallpaper_tab;

use ratatui::prelude::*;

use crate::app::{AppState, Tab};

pub fn render(frame: &mut Frame, state: &AppState) {
    let chunks = layout::main_layout(frame.area());

    layout::render_logo(frame, chunks[0], state);
    layout::render_tabs(frame, chunks[1], state);

    match state.tab {
        Tab::Wallpaper => wallpaper_tab::render(frame, chunks[2], state),
        Tab::Theme => theme_tab::render(frame, chunks[2], state),
        Tab::Reload => reload_tab::render(frame, chunks[2], state),
        Tab::Settings => settings_tab::render(frame, chunks[2], state),
    }

    layout::render_status(frame, chunks[3], state);
    layout::render_footer(frame, chunks[4], state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppState;
    use crate::theme::{PywalColorMap, PywalColors, PywalSpecial, TuiTheme};
    use ratatui::{backend::TestBackend, Terminal};

    fn render_state(state: &AppState) {
        let backend = TestBackend::new(80, 34);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, state)).unwrap();
    }

    fn sample_pywal_colors() -> PywalColors {
        PywalColors {
            wallpaper: Some("/tmp/wall.png".into()),
            colors: PywalColorMap {
                color0: "#1a1b26".into(),
                color1: "#f7768e".into(),
                color2: "#9ece6a".into(),
                color3: "#e0af68".into(),
                color4: "#7aa2f7".into(),
                color5: "#bb9af7".into(),
                color6: "#7dcfff".into(),
                color7: "#a9b1d6".into(),
                color8: "#414868".into(),
                color9: "#f7768e".into(),
                color10: "#9ece6a".into(),
                color11: "#e0af68".into(),
                color12: "#7aa2f7".into(),
                color13: "#bb9af7".into(),
                color14: "#7dcfff".into(),
                color15: "#c0caf5".into(),
            },
            special: PywalSpecial {
                background: "#1a1b26".into(),
                foreground: "#c0caf5".into(),
                cursor: "#c0caf5".into(),
            },
        }
    }

    #[test]
    fn render_wallpaper_tab_no_panic() {
        let mut state = AppState::test_state();
        state.tab = Tab::Wallpaper;
        render_state(&state);
    }

    #[test]
    fn render_theme_tab_no_panic() {
        let mut state = AppState::test_state();
        state.tab = Tab::Theme;
        render_state(&state);
    }

    #[test]
    fn render_reload_tab_no_panic() {
        let mut state = AppState::test_state();
        state.tab = Tab::Reload;
        render_state(&state);
    }

    #[test]
    fn render_settings_tab_no_panic() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        render_state(&state);
    }

    #[test]
    fn render_theme_tab_with_pywal_colors() {
        let mut state = AppState::test_state();
        state.tab = Tab::Theme;
        let colors = sample_pywal_colors();
        state.tui_theme = TuiTheme::from_pywal(&colors);
        state.pywal_colors = Some(colors);
        render_state(&state);
    }

    #[test]
    fn render_settings_tab_editing_mode() {
        let mut state = AppState::test_state();
        state.tab = Tab::Settings;
        state.editing_setting = true;
        state.edit_buffer = "/new/path".into();
        render_state(&state);
    }

    #[test]
    fn render_wallpaper_tab_empty_list() {
        let mut state = AppState::test_state();
        state.tab = Tab::Wallpaper;
        state.wallpapers.clear();
        render_state(&state);
    }
}

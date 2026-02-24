mod layout;
mod reload_tab;
mod settings_tab;
mod theme_tab;
mod wallpaper_tab;

use ratatui::prelude::*;

use crate::app::{AppState, Tab};

pub fn render(frame: &mut Frame, state: &AppState) {
    let chunks = layout::main_layout(frame.area());

    layout::render_tabs(frame, chunks[0], state);

    match state.tab {
        Tab::Wallpaper => wallpaper_tab::render(frame, chunks[1], state),
        Tab::Theme => theme_tab::render(frame, chunks[1], state),
        Tab::Reload => reload_tab::render(frame, chunks[1], state),
        Tab::Settings => settings_tab::render(frame, chunks[1], state),
    }

    layout::render_status(frame, chunks[2], state);
    layout::render_footer(frame, chunks[3], state);
}

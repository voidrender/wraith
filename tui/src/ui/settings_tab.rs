use ratatui::{
    prelude::*,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

use crate::app::{AppState, SettingsField};

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let items: Vec<ListItem> = SettingsField::ALL
        .iter()
        .enumerate()
        .map(|(i, field)| {
            let marker = if i == state.settings_index {
                "▸ "
            } else {
                "  "
            };

            let value = if state.editing_setting && i == state.settings_index {
                format!("{}▏", state.edit_buffer)
            } else if field.is_cyclable() && i == state.settings_index {
                format!("‹ {} ›", current_value(state, field))
            } else {
                current_value(state, field)
            };

            let label_style = if i == state.settings_index {
                Style::default()
                    .fg(state.tui_theme.accent)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(state.tui_theme.fg)
            };

            let value_style = if state.editing_setting && i == state.settings_index {
                Style::default().fg(state.tui_theme.highlight)
            } else {
                Style::default().fg(state.tui_theme.subtle)
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!("{}{:<22}", marker, field.label()), label_style),
                Span::styled(value, value_style),
            ]))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(state.tui_theme.subtle))
            .title(" Settings ")
            .title_style(Style::default().fg(state.tui_theme.accent)),
    );

    frame.render_widget(list, area);
}

fn current_value(state: &AppState, field: &SettingsField) -> String {
    match field {
        SettingsField::WallpaperDir => state.config.wallpaper_dir.clone(),
        SettingsField::RandomInterval => {
            if state.config.random_interval == 0 {
                "off".into()
            } else {
                format!("{}m", state.config.random_interval)
            }
        }
        SettingsField::TransitionType => state.config.awww.transition_type.clone(),
        SettingsField::TransitionDuration => state.config.awww.transition_duration.to_string(),
        SettingsField::TransitionFps => state.config.awww.transition_fps.to_string(),
        SettingsField::TransitionPos => state.config.awww.transition_pos.clone(),
        SettingsField::CursorTheme => state.config.cursor.theme.clone(),
        SettingsField::CursorSize => format!("{}px", state.config.cursor.size),
    }
}

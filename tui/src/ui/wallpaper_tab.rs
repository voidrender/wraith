use ratatui::{
    prelude::*,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::app::AppState;

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    if state.wallpapers.is_empty() {
        let msg = Paragraph::new("No wallpapers found. Check wallpaper_dir in settings.")
            .style(Style::default().fg(state.tui_theme.subtle))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(state.tui_theme.subtle))
                    .title(" Wallpapers "),
            );
        frame.render_widget(msg, area);
        return;
    }

    let items: Vec<ListItem> = state
        .wallpapers
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "???".into());

            let marker = if i == state.wallpaper_index {
                "▸ "
            } else {
                "  "
            };

            let style = if i == state.wallpaper_index {
                Style::default()
                    .fg(state.tui_theme.accent)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(state.tui_theme.fg)
            };

            ListItem::new(Line::from(Span::styled(format!("{}{}", marker, name), style)))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(state.tui_theme.subtle))
            .title(" Wallpapers ")
            .title_style(Style::default().fg(state.tui_theme.accent)),
    );

    frame.render_widget(list, area);
}

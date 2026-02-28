use ratatui::{
    prelude::*,
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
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
        .map(|path| {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "???".into());

            ListItem::new(name).style(Style::default().fg(state.tui_theme.fg))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(state.tui_theme.subtle))
                .title(" Wallpapers ")
                .title_style(Style::default().fg(state.tui_theme.accent)),
        )
        .highlight_symbol("▸ ")
        .highlight_style(
            Style::default()
                .fg(state.tui_theme.accent)
                .add_modifier(Modifier::BOLD),
        );

    let mut list_state = ListState::default().with_selected(Some(state.wallpaper_index));
    frame.render_stateful_widget(list, area, &mut list_state);
}

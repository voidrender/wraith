use ratatui::{
    prelude::*,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Frame,
};

use crate::app::AppState;

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let items: Vec<ListItem> = state
        .reload_results
        .iter()
        .enumerate()
        .map(|(i, (app, result))| {
            let marker = if i == state.reload_index {
                "▸ "
            } else {
                "  "
            };

            let status_str = match result {
                None => Span::styled("  —", Style::default().fg(state.tui_theme.subtle)),
                Some(true) => Span::styled("  ✓", Style::default().fg(state.tui_theme.success)),
                Some(false) => Span::styled("  ✗", Style::default().fg(state.tui_theme.error)),
            };

            let name_style = if i == state.reload_index {
                Style::default()
                    .fg(state.tui_theme.accent)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(state.tui_theme.fg)
            };

            ListItem::new(Line::from(vec![
                Span::styled(format!("{}{}", marker, app.name()), name_style),
                status_str,
            ]))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(state.tui_theme.subtle))
            .title(" Reload ")
            .title_style(Style::default().fg(state.tui_theme.accent)),
    );

    frame.render_widget(list, area);
}

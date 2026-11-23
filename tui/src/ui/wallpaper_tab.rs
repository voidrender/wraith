use ratatui::{
    layout::{Constraint, Layout},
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

    let filtered = state.filtered_indices();
    let show_filter_bar = state.filtering || !state.filter_text.is_empty();

    let (filter_area, list_area) = if show_filter_bar {
        let chunks = Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).split(area);
        (Some(chunks[0]), chunks[1])
    } else {
        (None, area)
    };

    // Render filter input bar
    if let Some(filter_area) = filter_area {
        let border_color = if state.filtering {
            state.tui_theme.accent
        } else {
            state.tui_theme.subtle
        };

        let mut spans = vec![
            Span::styled("/ ", Style::default().fg(state.tui_theme.accent)),
            Span::styled(&state.filter_text, Style::default().fg(state.tui_theme.fg)),
        ];
        if state.filtering {
            spans.push(Span::styled(
                "▏",
                Style::default().fg(state.tui_theme.accent),
            ));
        }

        let input = Paragraph::new(Line::from(spans)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .title(" Filter ")
                .title_style(Style::default().fg(state.tui_theme.accent)),
        );
        frame.render_widget(input, filter_area);
    }

    // Build list from filtered indices
    let items: Vec<ListItem> = filtered
        .iter()
        .map(|&idx| {
            let name = state.wallpapers[idx]
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "???".into());
            ListItem::new(name).style(Style::default().fg(state.tui_theme.fg))
        })
        .collect();

    let title = if !state.filter_text.is_empty() {
        format!(
            " Wallpapers ({}/{}) ",
            filtered.len(),
            state.wallpapers.len()
        )
    } else {
        " Wallpapers ".to_string()
    };

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(state.tui_theme.subtle))
                .title(title)
                .title_style(Style::default().fg(state.tui_theme.accent)),
        )
        .highlight_symbol("▸ ")
        .highlight_style(
            Style::default()
                .fg(state.tui_theme.accent)
                .add_modifier(Modifier::BOLD),
        );

    // Map wallpaper_index to position within the filtered list
    let selected = filtered
        .iter()
        .position(|&idx| idx == state.wallpaper_index);

    let mut list_state = ListState::default().with_selected(selected);
    frame.render_stateful_widget(list, list_area, &mut list_state);
}

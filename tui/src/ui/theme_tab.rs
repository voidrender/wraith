use ratatui::{
    layout::{Constraint, Layout},
    prelude::*,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::AppState;
use crate::theme::hex_to_color;

pub fn render(frame: &mut Frame, area: Rect, state: &AppState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(state.tui_theme.subtle))
        .title(" Theme ")
        .title_style(Style::default().fg(state.tui_theme.accent));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::vertical([
        Constraint::Length(2), // mode display
        Constraint::Length(1), // spacer
        Constraint::Min(1),    // color palette
    ])
    .split(inner);

    // Mode line
    let mode_text = if state.light_mode { "Light" } else { "Dark" };
    let mode = Paragraph::new(Line::from(vec![
        Span::styled(
            " Mode: ",
            Style::default()
                .fg(state.tui_theme.fg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(mode_text, Style::default().fg(state.tui_theme.accent)),
        Span::raw("  (press 'l' to toggle, 'r' to regenerate)"),
    ]))
    .style(Style::default().fg(state.tui_theme.subtle));
    frame.render_widget(mode, chunks[0]);

    // Color palette
    let Some(colors) = &state.pywal_colors else {
        let msg = Paragraph::new(" No pywal colors loaded. Apply a wallpaper first.")
            .style(Style::default().fg(state.tui_theme.subtle));
        frame.render_widget(msg, chunks[2]);
        return;
    };

    let all_hex = colors.all_colors();
    let mut lines = Vec::new();

    for (i, hex) in all_hex.iter().enumerate() {
        let color = hex_to_color(hex);
        let swatch = Span::styled("  ██  ", Style::default().fg(color));
        let label = Span::styled(
            format!("color{:<2}  {}", i, hex),
            Style::default().fg(state.tui_theme.fg),
        );
        lines.push(Line::from(vec![
            Span::raw(" "),
            swatch,
            Span::raw(" "),
            label,
        ]));
    }

    // Add special colors
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::raw(" "),
        Span::styled(
            "  ██  ",
            Style::default().fg(hex_to_color(&colors.special.background)),
        ),
        Span::raw(" "),
        Span::styled(
            format!("bg      {}", &colors.special.background),
            Style::default().fg(state.tui_theme.fg),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::raw(" "),
        Span::styled(
            "  ██  ",
            Style::default().fg(hex_to_color(&colors.special.foreground)),
        ),
        Span::raw(" "),
        Span::styled(
            format!("fg      {}", &colors.special.foreground),
            Style::default().fg(state.tui_theme.fg),
        ),
    ]));

    let palette = Paragraph::new(lines);
    frame.render_widget(palette, chunks[2]);
}

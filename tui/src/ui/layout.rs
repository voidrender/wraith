use ratatui::{
    layout::{Constraint, Layout, Rect},
    prelude::*,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Tabs},
    Frame,
};

use crate::app::{AppState, Tab};

pub fn main_layout(area: Rect) -> Vec<Rect> {
    Layout::vertical([
        Constraint::Length(3),  // tabs
        Constraint::Min(1),    // content
        Constraint::Length(3),  // status
        Constraint::Length(1),  // footer
    ])
    .split(area)
    .to_vec()
}

pub fn render_tabs(frame: &mut Frame, area: Rect, state: &AppState) {
    let titles: Vec<Line> = Tab::ALL
        .iter()
        .map(|t| Line::from(Span::raw(t.title())))
        .collect();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(state.tui_theme.subtle))
                .title(" wraith ")
                .title_style(Style::default().fg(state.tui_theme.accent).add_modifier(Modifier::BOLD)),
        )
        .select(state.tab.index())
        .style(Style::default().fg(state.tui_theme.fg))
        .highlight_style(
            Style::default()
                .fg(state.tui_theme.accent)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )
        .divider(Span::raw(" │ "));

    frame.render_widget(tabs, area);
}

pub fn render_status(frame: &mut Frame, area: Rect, state: &AppState) {
    let status = Paragraph::new(Line::from(vec![
        Span::styled(
            " Status: ",
            Style::default()
                .fg(state.tui_theme.subtle)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(&state.status, Style::default().fg(state.tui_theme.fg)),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(state.tui_theme.subtle)),
    );

    frame.render_widget(status, area);
}

pub fn render_footer(frame: &mut Frame, area: Rect, state: &AppState) {
    let hints = match state.tab {
        Tab::Wallpaper => "q:quit  Tab:switch  j/k:navigate  Enter:apply",
        Tab::Theme => "q:quit  Tab:switch  l:light/dark  r:regenerate",
        Tab::Reload => "q:quit  Tab:switch  j/k:navigate  Enter:reload  a:all",
        Tab::Settings => {
            if state.editing_setting {
                "Enter:save  Esc:cancel"
            } else {
                "q:quit  Tab:switch  j/k:navigate  Enter:edit"
            }
        }
    };

    let footer = Paragraph::new(Span::styled(
        format!(" {}", hints),
        Style::default().fg(state.tui_theme.subtle),
    ));

    frame.render_widget(footer, area);
}

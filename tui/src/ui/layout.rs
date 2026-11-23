use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Tabs},
    Frame,
};

use crate::app::{AppState, SettingsField, Tab};

const LOGO: &str = r#" █     █░ ██▀███   ▄▄▄       ██▓▄▄▄█████▓ ██░ ██
▓█░ █ ░█░▓██ ▒ ██▒▒████▄    ▓██▒▓  ██▒ ▓▒▓██░ ██▒
▒█░ █ ░█ ▓██ ░▄█ ▒▒██  ▀█▄  ▒██▒▒ ▓██░ ▒░▒██▀▀██░
░█░ █ ░█ ▒██▀▀█▄  ░██▄▄▄▄██ ░██░░ ▓██▓ ░ ░▓█ ░██
░░██▒██▓ ░██▓ ▒██▒ ▓█   ▓██▒░██░  ▒██▒ ░ ░▓█▒░██▓
░ ▓░▒ ▒  ░ ▒▓ ░▒▓░ ▒▒   ▓▒█░░▓    ▒ ░░    ▒ ░░▒░▒
  ▒ ░ ░    ░▒ ░ ▒░  ▒   ▒▒ ░ ▒ ░    ░     ▒ ░▒░ ░
  ░   ░    ░░   ░   ░   ▒    ▒ ░  ░       ░  ░░ ░
    ░       ░           ░  ░ ░             ░  ░  ░"#;

pub const LOGO_HEIGHT: u16 = 9;

pub fn main_layout(area: Rect) -> Vec<Rect> {
    Layout::vertical([
        Constraint::Length(LOGO_HEIGHT), // logo
        Constraint::Length(3),           // tabs
        Constraint::Min(1),              // content
        Constraint::Length(3),           // status
        Constraint::Length(1),           // footer
    ])
    .split(area)
    .to_vec()
}

pub fn render_logo(frame: &mut Frame, area: Rect, state: &AppState) {
    let lines: Vec<Line> = LOGO
        .lines()
        .map(|l| Line::from(Span::styled(l, Style::default().fg(state.tui_theme.accent))))
        .collect();

    let logo = Paragraph::new(lines).alignment(ratatui::layout::Alignment::Center);

    frame.render_widget(logo, area);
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
                .title_style(
                    Style::default()
                        .fg(state.tui_theme.accent)
                        .add_modifier(Modifier::BOLD),
                ),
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
        Tab::Wallpaper => {
            if state.filtering {
                "Esc:cancel  Enter:search  \u{2191}/\u{2193}:navigate"
            } else if !state.filter_text.is_empty() {
                "q:quit  Esc:clear  /:edit  j/k:navigate  r:random  Enter:apply"
            } else {
                "q:quit  Tab:switch  j/k:navigate  /:filter  r:random  Enter:apply"
            }
        }
        Tab::Theme => "q:quit  Tab:switch  l:light/dark  r:regenerate",
        Tab::Reload => "q:quit  Tab:switch  j/k:navigate  Enter:reload  a:all",
        Tab::Settings => {
            if state.editing_setting {
                "Enter:save  Esc:cancel"
            } else if SettingsField::ALL[state.settings_index].is_cyclable() {
                "q:quit  Tab:switch  j/k:navigate  h/l:cycle  Enter:edit"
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

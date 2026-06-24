pub mod cluster;
pub mod dashboard;
pub mod jobs;
pub mod submit;
pub mod users;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Tabs, Wrap},
    Frame,
};

use crate::app::{App, PopupKind, Tab};

// ─── Shared colour palette ────────────────────────────────────────────────────
// Rules:
//   - Use named 16-colour ANSI values only — terminals remap them to their own
//     palette, so they stay readable on both dark and light backgrounds.
//   - Never use Color::DarkGray as foreground on dark terminals (near-invisible).
//   - Color::Gray is the safe "secondary text" choice.

pub const C_ACCENT: Color = Color::Cyan;
pub const C_HEADER: Color = Color::White;   // column headers — bold+white, not yellow
pub const C_DIM:    Color = Color::Gray;    // secondary labels — Gray, not DarkGray
pub const C_GOOD:   Color = Color::Green;
pub const C_WARN:   Color = Color::Yellow;
pub const C_BAD:    Color = Color::Red;

pub fn style_selected() -> Style {
    // Blue bg + white fg gives strong contrast on any terminal background
    Style::default().bg(Color::Blue).fg(Color::White).add_modifier(Modifier::BOLD)
}
pub fn style_header() -> Style {
    Style::default().fg(C_HEADER).add_modifier(Modifier::BOLD)
}
pub fn style_accent() -> Style {
    Style::default().fg(C_ACCENT)
}
pub fn style_dim() -> Style {
    Style::default().fg(C_DIM)  // Color::Gray — readable everywhere
}

// ─── Root renderer ────────────────────────────────────────────────────────────

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // title bar
            Constraint::Length(2), // tab bar
            Constraint::Min(0),    // content
            Constraint::Length(1), // status / key hints
        ])
        .split(area);

    render_titlebar(frame, app, chunks[0]);
    render_tabs(frame, app, chunks[1]);

    match app.tab {
        Tab::Dashboard => dashboard::render(frame, app, chunks[2]),
        Tab::Jobs      => jobs::render(frame, app, chunks[2]),
        Tab::Submit    => submit::render(frame, app, chunks[2]),
        Tab::Cluster   => cluster::render(frame, app, chunks[2]),
        Tab::Users     => users::render(frame, app, chunks[2]),
    }

    render_statusbar(frame, app, chunks[3]);

    if app.show_help {
        render_help_overlay(frame, app, area);
    }
    if let Some(popup) = &app.popup {
        render_popup(frame, popup, area);
    }
}

// ─── Title bar ────────────────────────────────────────────────────────────────

fn render_titlebar(frame: &mut Frame, app: &App, area: Rect) {
    let user = crate::slurm::SlurmClient::current_user();
    let refresh_in = app.refresh_secs.saturating_sub(app.last_refresh.elapsed().as_secs());
    let right = format!(" {} │ refresh in {}s ", user, refresh_in);
    let left = " slurmui  v0.1 ";
    let mid_width = area.width.saturating_sub(left.len() as u16 + right.len() as u16);
    let title = format!("{}{:>width$}{}", left, right, "", width = mid_width as usize);
    let para = Paragraph::new(title)
        .style(Style::default().fg(Color::Black).bg(C_ACCENT).add_modifier(Modifier::BOLD));
    frame.render_widget(para, area);
}

// ─── Tab bar ──────────────────────────────────────────────────────────────────

fn render_tabs(frame: &mut Frame, app: &App, area: Rect) {
    let titles: Vec<Line> = Tab::titles()
        .iter()
        .map(|t| Line::from(Span::raw(*t)))
        .collect();
    let tabs = Tabs::new(titles)
        .select(app.tab.index())
        .block(Block::default().borders(Borders::BOTTOM).border_style(style_dim()))
        .style(Style::default().fg(Color::White))
        .highlight_style(
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )
        .divider("│");
    frame.render_widget(tabs, area);
}

// ─── Status bar ───────────────────────────────────────────────────────────────

fn render_statusbar(frame: &mut Frame, app: &App, area: Rect) {
    let hints = match app.tab {
        Tab::Dashboard => "  r Refresh  s Submit  ? Help  q Quit",
        Tab::Jobs      => "  ↑↓/jk Navigate  Space Mark  Enter Details  c Cancel  h Hold  l Release",
        Tab::Submit    => "  Tab Next field  Enter Confirm  Esc Back  q Quit",
        Tab::Cluster   => "  ↑↓/jk Select partition  Tab Switch pane  Esc Clear filter",
        Tab::Users     => "  Type username · Enter search · Esc focus list · / or i edit · ↑↓ navigate",
    };
    let loading = if app.loading { " [loading…]" } else { "" };
    let text = format!(" {} │ {}{}", app.status, &hints[2..], loading);
    let para = Paragraph::new(text).style(Style::default().fg(Color::Gray));
    frame.render_widget(para, area);
}

// ─── Help overlay ─────────────────────────────────────────────────────────────

fn render_help_overlay(frame: &mut Frame, _app: &App, area: Rect) {
    let lines = vec![
        Line::from(vec![Span::styled("  GLOBAL", style_header())]),
        Line::from("  1-5 / Tab    Switch tabs"),
        Line::from("  r            Refresh data"),
        Line::from("  q / Ctrl-C   Quit"),
        Line::from("  ?            Toggle this help"),
        Line::from(""),
        Line::from(vec![Span::styled("  MY JOBS", style_header())]),
        Line::from("  ↑↓ / j/k     Navigate list"),
        Line::from("  Enter        Toggle job details"),
        Line::from("  c            Cancel selected job"),
        Line::from("  h            Hold selected job"),
        Line::from("  l            Release selected job"),
        Line::from("  s            Go to Submit tab"),
        Line::from(""),
        Line::from(vec![Span::styled("  SUBMIT WIZARD", style_header())]),
        Line::from("  Tab / ↑↓     Move between fields"),
        Line::from("  Enter        Confirm / advance step"),
        Line::from("  Esc          Go back one step"),
        Line::from(""),
        Line::from(vec![Span::styled("  CLUSTER", style_header())]),
        Line::from("  ↑↓ / j/k     Select partition"),
        Line::from("  Tab          Switch to node list"),
        Line::from("  Esc          Clear filter"),
        Line::from(""),
        Line::from(vec![Span::styled("  Press any key to close", style_dim())]),
    ];

    let popup_area = centered_rect(60, 80, area);
    frame.render_widget(Clear, popup_area);
    let block = Block::default()
        .title(" Help ")
        .borders(Borders::ALL)
        .border_style(style_accent());
    let para = Paragraph::new(lines).block(block);
    frame.render_widget(para, popup_area);
}

// ─── Confirmation / info popup ────────────────────────────────────────────────

fn render_popup(frame: &mut Frame, popup: &PopupKind, area: Rect) {
    let (title, message, is_destructive) = match popup {
        PopupKind::Confirm { title, message, action, .. } => {
            let destructive = matches!(action, crate::app::JobAction::Cancel);            (title.as_str(), message.as_str(), destructive)
        }
        PopupKind::Info { title, message } => (title.as_str(), message.as_str(), false),
    };
    let is_confirm = matches!(popup, PopupKind::Confirm { .. });

    let mut lines = vec![Line::from("")];
    for msg_line in message.split('\n') {
        lines.push(Line::from(format!("  {}", msg_line)));
    }
    lines.push(Line::from(""));

    if is_confirm {
        let yes_style = if is_destructive {
            Style::default().fg(C_BAD).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(C_GOOD).add_modifier(Modifier::BOLD)
        };
        lines.push(Line::from(vec![
            Span::raw("  "),
            Span::styled("[Y] Yes, proceed", yes_style),
            Span::raw("    "),
            Span::styled("[N / Esc]  No, go back", style_dim()),
        ]));
    } else {
        lines.push(Line::from(vec![Span::styled(
            "  Press any key to close",
            style_dim(),
        )]));
    }
    lines.push(Line::from(""));

    let popup_area = centered_rect(58, 35, area);
    frame.render_widget(Clear, popup_area);
    let border_style = if is_destructive {
        Style::default().fg(C_BAD)
    } else if is_confirm {
        Style::default().fg(C_WARN)
    } else {
        Style::default().fg(C_GOOD)
    };
    let block = Block::default()
        .title(format!(" {} ", title))
        .borders(Borders::ALL)
        .border_style(border_style);
    let para = Paragraph::new(lines).block(block).wrap(Wrap { trim: false });
    frame.render_widget(para, popup_area);
}

// ─── Utility: centred percentage rect ────────────────────────────────────────

pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

/// Draw a labelled text input field with a cursor when focused.
pub fn render_field(
    frame: &mut Frame,
    label: &str,
    value: &str,
    area: Rect,
    focused: bool,
) {
    let cursor = if focused { "█" } else { "" };
    let style = if focused {
        Style::default().fg(Color::White)
    } else {
        style_dim()
    };
    let border_style = if focused { style_accent() } else { style_dim() };
    let text = format!("{}{}", value, cursor);
    let block = Block::default()
        .title(format!(" {} ", label))
        .borders(Borders::ALL)
        .border_style(border_style);
    let para = Paragraph::new(text).style(style).block(block);
    frame.render_widget(para, area);
}

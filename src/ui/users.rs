use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Wrap},
    Frame,
};

use crate::app::App;
use super::{style_dim, style_header, style_selected, C_ACCENT, C_DIM};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let show_details = app.users_state.show_details
        && app.users_state.table_state.selected().is_some()
        && !app.users_state.jobs.is_empty();

    let chunks = if show_details {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),   // search bar
                Constraint::Min(0),      // job table
                Constraint::Length(1),   // action bar
                Constraint::Percentage(38), // details
            ])
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .split(area)
    };

    render_search_bar(frame, app, chunks[0]);
    render_jobs(frame, app, chunks[1]);
    render_action_bar(frame, app, chunks[2]);
    if show_details {
        render_details(frame, app, chunks[3]);
    }
}

// ─── Search bar ───────────────────────────────────────────────────────────────

fn render_search_bar(frame: &mut Frame, app: &App, area: Rect) {
    let focused = app.users_state.search_focused;
    let cursor = if focused { "█" } else { "" };
    let input_text = format!("{}{}", app.users_state.input, cursor);

    let (border_style, title) = if focused {
        (
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD),
            " Search user's jobs  (type username · Enter search · Esc focus list) ",
        )
    } else {
        (
            style_dim(),
            " Search user's jobs  (/ or i to edit) ",
        )
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(border_style);

    let para = Paragraph::new(Span::styled(
        input_text,
        if focused {
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        },
    ))
    .block(block);

    frame.render_widget(para, area);
}

// ─── Job table ────────────────────────────────────────────────────────────────

fn render_jobs(frame: &mut Frame, app: &mut App, area: Rect) {
    // Empty / error / prompt states
    if app.users_state.searched_user.is_empty() {
        let msg = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "  Type a username above and press Enter to view their jobs.",
                Style::default().fg(Color::Gray),
            )),
        ])
        .block(Block::default().borders(Borders::ALL).border_style(style_dim()));
        frame.render_widget(msg, area);
        return;
    }

    if let Some(err) = &app.users_state.error.clone() {
        let msg = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                format!("  Error: {}", err),
                Style::default().fg(Color::Red),
            )),
        ])
        .block(Block::default()
            .title(format!(" Jobs for {} ", app.users_state.searched_user))
            .borders(Borders::ALL)
            .border_style(style_dim()))
        .wrap(Wrap { trim: false });
        frame.render_widget(msg, area);
        return;
    }

    if app.users_state.jobs.is_empty() {
        let msg = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                format!("  No active jobs found for \"{}\".", app.users_state.searched_user),
                Style::default().fg(Color::Gray),
            )),
        ])
        .block(Block::default()
            .title(format!(" Jobs for {} ", app.users_state.searched_user))
            .borders(Borders::ALL)
            .border_style(style_dim()));
        frame.render_widget(msg, area);
        return;
    }

    let total = app.users_state.jobs.len();
    let active = app.users_state.jobs.iter().filter(|j| j.state.is_active()).count();
    let title = format!(
        " Jobs for {}  ·  {} total  {} active ",
        app.users_state.searched_user, total, active
    );

    let header = Row::new(["ID", "Name", "State", "Partition", "CPUs", "Memory",
                            "Time Limit", "Time Used", "Nodes", "Reason"])
        .style(style_header())
        .height(1);

    let rows: Vec<Row> = app.users_state.jobs.iter().map(|job| {
        Row::new(vec![
            Cell::from(job.id.clone()),
            Cell::from(truncate(&job.name, 22)),
            Cell::from(Span::styled(
                format!("{:<10}", job.state.label()),
                Style::default().fg(job.state.color()).add_modifier(Modifier::BOLD),
            )),
            Cell::from(job.partition.clone()),
            Cell::from(job.cpus.to_string()),
            Cell::from(job.memory.clone()),
            Cell::from(job.time_limit.clone()),
            Cell::from(if job.time_used.trim() == "0:00" || job.time_used.is_empty() {
                "–".to_string()
            } else {
                job.time_used.clone()
            }),
            Cell::from(if job.nodes.is_empty() { "–".to_string() } else { job.nodes.clone() }),
            Cell::from(Span::styled(
                truncate(&job.reason, 16),
                Style::default().fg(
                    if job.reason.is_empty() || job.reason == "None" { C_DIM }
                    else { Color::Yellow }
                ),
            )),
        ])
    }).collect();

    let table = Table::new(rows, [
        Constraint::Length(9),
        Constraint::Min(18),
        Constraint::Length(11),
        Constraint::Length(10),
        Constraint::Length(5),
        Constraint::Length(7),
        Constraint::Length(11),
        Constraint::Length(10),
        Constraint::Length(12),
        Constraint::Min(12),
    ])
    .header(header)
    .block(Block::default().title(title).borders(Borders::ALL).border_style(style_dim()))
    .highlight_style(style_selected())
    .highlight_symbol("►");

    frame.render_stateful_widget(table, area, &mut app.users_state.table_state);

    if app.users_state.table_state.selected().is_none() && !app.users_state.jobs.is_empty() {
        app.users_state.table_state.select(Some(0));
    }
}

// ─── Action bar ───────────────────────────────────────────────────────────────

fn render_action_bar(frame: &mut Frame, app: &App, area: Rect) {
    let (keys, hint): (&[(&str, &str)], &str) = if app.users_state.search_focused {
        (
            &[("Enter", "search"), ("Esc", "focus list"), ("Ctrl-U", "clear")],
            "",
        )
    } else {
        (
            &[
                ("/ or i", "edit search"),
                ("↑↓ / j/k", "navigate"),
                ("Enter", "details"),
            ],
            "",
        )
    };

    let mut spans = vec![Span::raw("  ")];
    for (i, (key, label)) in keys.iter().enumerate() {
        spans.push(Span::styled(*key, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)));
        spans.push(Span::styled(format!(" {}  ", label), style_dim()));
        if i < keys.len() - 1 {
            spans.push(Span::styled("·  ", style_dim()));
        }
    }
    if !hint.is_empty() {
        spans.push(Span::styled(hint, style_dim()));
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(Color::Black)),
        area,
    );
}

// ─── Detail pane ─────────────────────────────────────────────────────────────

fn render_details(frame: &mut Frame, app: &App, area: Rect) {
    let Some(idx) = app.users_state.table_state.selected() else { return };
    let Some(job) = app.users_state.jobs.get(idx) else { return };

    let title = format!(" Job {} — {} ", job.id, job.name);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(Block::default().borders(Borders::ALL).inner(area));

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(C_ACCENT));
    frame.render_widget(block, area);

    let left = vec![
        dline("State",     Span::styled(job.state.label(),
            Style::default().fg(job.state.color()).add_modifier(Modifier::BOLD))),
        dline("Partition",  Span::raw(&job.partition)),
        dline("Account",    Span::raw(&job.account)),
        dline("QOS",        Span::raw(&job.qos)),
        dline("CPUs",       Span::raw(job.cpus.to_string())),
        dline("Memory",     Span::raw(&job.memory)),
        dline("Nodes",      Span::raw(if job.nodes.is_empty() { "–" } else { &job.nodes })),
        dline("Num Nodes",  Span::raw(job.num_nodes.to_string())),
    ];
    let right = vec![
        dline("Time Limit", Span::raw(&job.time_limit)),
        dline("Time Used",  Span::raw(&job.time_used)),
        dline("GPUs/GRES",  Span::raw(if job.gres.is_empty() || job.gres == "N/A" { "–" } else { &job.gres })),
        dline("Reason",     Span::styled(
            if job.reason.is_empty() { "–" } else { &job.reason },
            Style::default().fg(if job.reason.is_empty() { C_DIM } else { Color::Yellow }),
        )),
        dline("Work Dir",   Span::raw(truncate(&job.work_dir, 36))),
        dline("Script",     Span::raw(truncate(&job.command, 36))),
        dline("User",       Span::raw(&job.user)),
    ];

    frame.render_widget(Paragraph::new(left),  cols[0]);
    frame.render_widget(Paragraph::new(right), cols[1]);
}

fn dline<'a>(label: &'a str, value: Span<'a>) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("{:<14} ", label), Style::default().fg(Color::Gray)),
        value,
    ])
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() }
    else { format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>()) }
}

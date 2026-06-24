use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

use crate::app::App;
use super::{style_dim, style_header, style_selected, C_DIM};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let show_details = app.jobs_state.show_details
        && app.jobs_state.table_state.selected().is_some();

    // Fixed layout — no shifting when search opens (it uses a popup overlay instead)
    let chunks = if show_details {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(0),
                Constraint::Length(1),
                Constraint::Percentage(38),
            ])
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(area)
    };

    render_job_table(frame, app, chunks[0]);
    render_action_bar(frame, app, chunks[1]);
    if show_details {
        render_job_details(frame, app, chunks[2]);
    }
}

// ─── Action bar ───────────────────────────────────────────────────────────────

fn render_action_bar(frame: &mut Frame, app: &App, area: Rect) {
    let sel = app.jobs_state.selected_jobs.len();
    let has_sel = sel > 0;

    let keys: &[(&str, &str)] = &[
        ("u", "search user"),
        ("Space", "mark"),
        ("a", "mark all"),
        ("Enter", "details"),
        ("c", "cancel"),
        ("h", "hold"),
        ("l", "release"),
        ("s", "submit"),
        ("r", "refresh"),
    ];

    let mut spans = vec![Span::raw("  ")];
    for (i, (key, label)) in keys.iter().enumerate() {
        let key_style = match *key {
            "c" | "h" | "l" if has_sel =>
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            _ => Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        };
        spans.push(Span::styled(*key, key_style));
        spans.push(Span::styled(format!(" {}", label), style_dim()));
        if i < keys.len() - 1 {
            spans.push(Span::styled("  ·  ", style_dim()));
        }
    }
    if has_sel {
        spans.push(Span::styled(
            format!("  ──  {} job{} marked", sel, if sel == 1 { "" } else { "s" }),
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ));
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(Color::Black)),
        area,
    );
}

// ─── Job table ────────────────────────────────────────────────────────────────

fn render_job_table(frame: &mut Frame, app: &mut App, area: Rect) {
    let total = app.my_jobs.len();
    let active = app.my_jobs.iter().filter(|j| j.state.is_active()).count();
    let sel_count = app.jobs_state.selected_jobs.len();

    let owner = if app.jobs_state.user_filter.is_empty() {
        "My Jobs".to_string()
    } else {
        format!("Jobs — {}", app.jobs_state.user_filter)
    };

    let title = if sel_count > 0 {
        format!(" {}  {} total  {} active  ── {} selected ", owner, total, active, sel_count)
    } else {
        format!(" {}  {} total  {} active ", owner, total, active)
    };

    let header = Row::new([
        "  ", "ID", "Name", "State", "Partition", "CPUs", "Memory",
        "Time Limit", "Time Used", "Nodes", "Reason",
    ])
    .style(style_header())
    .height(1);

    let rows: Vec<Row> = app.my_jobs.iter().map(|job| {
        let is_checked = app.jobs_state.selected_jobs.contains(&job.id);
        let check_cell = Cell::from(Span::styled(
            if is_checked { " ✓" } else { "  " },
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ));
        let state_cell = Cell::from(Span::styled(
            format!("{:<10}", job.state.label()),
            Style::default().fg(job.state.color()).add_modifier(Modifier::BOLD),
        ));
        Row::new(vec![
            check_cell,
            Cell::from(job.id.clone()),
            Cell::from(truncate(&job.name, 22)),
            state_cell,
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
                truncate(&job.reason, 18),
                Style::default().fg(
                    if job.reason.is_empty() || job.reason == "None" || job.reason == "N/A" {
                        C_DIM
                    } else {
                        Color::Yellow
                    }
                ),
            )),
        ])
        .style(if is_checked { Style::default().fg(Color::Cyan) } else { Style::default() })
    }).collect();

    let table = Table::new(rows, [
        Constraint::Length(3),
        Constraint::Length(8),
        Constraint::Min(18),
        Constraint::Length(11),
        Constraint::Length(10),
        Constraint::Length(5),
        Constraint::Length(7),
        Constraint::Length(11),
        Constraint::Length(10),
        Constraint::Length(12),
        Constraint::Min(14),
    ])
    .header(header)
    .block(Block::default().title(title).borders(Borders::ALL).border_style(style_dim()))
    .highlight_style(style_selected())
    .highlight_symbol("►");

    frame.render_stateful_widget(table, area, &mut app.jobs_state.table_state);

    if app.jobs_state.table_state.selected().is_none() && !app.my_jobs.is_empty() {
        app.jobs_state.table_state.select(Some(0));
    }
}

// ─── Job details pane ─────────────────────────────────────────────────────────

fn render_job_details(frame: &mut Frame, app: &App, area: Rect) {
    let Some(idx) = app.jobs_state.table_state.selected() else { return };
    let Some(job) = app.my_jobs.get(idx) else { return };

    let title = format!(" Job {} — {} ", job.id, job.name);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(Block::default().borders(Borders::ALL).inner(area));

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(super::C_ACCENT));
    frame.render_widget(block, area);

    let left = vec![
        detail_line("State",     Span::styled(job.state.label(),
            Style::default().fg(job.state.color()).add_modifier(Modifier::BOLD))),
        detail_line("Partition",  Span::raw(&job.partition)),
        detail_line("Account",    Span::raw(&job.account)),
        detail_line("QOS",        Span::raw(&job.qos)),
        detail_line("CPUs",       Span::raw(job.cpus.to_string())),
        detail_line("Memory",     Span::raw(&job.memory)),
        detail_line("Nodes",      Span::raw(if job.nodes.is_empty() { "–" } else { &job.nodes })),
        detail_line("Num Nodes",  Span::raw(job.num_nodes.to_string())),
    ];

    let right = vec![
        detail_line("Time Limit",  Span::raw(&job.time_limit)),
        detail_line("Time Used",   Span::raw(&job.time_used)),
        detail_line("GPUs/GRES",   Span::raw(if job.gres.is_empty() || job.gres == "N/A" { "–" } else { &job.gres })),
        detail_line("Reason",      Span::styled(
            if job.reason.is_empty() { "–" } else { &job.reason },
            Style::default().fg(if job.reason.is_empty() { C_DIM } else { Color::Yellow }),
        )),
        detail_line("Working Dir", Span::raw(truncate(&job.work_dir, 36))),
        detail_line("Script",      Span::raw(truncate(&job.command, 36))),
        detail_line("User",        Span::raw(&job.user)),
        detail_line("Submit Time", Span::raw(
            job.submit_time.map(|t| t.format("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_else(|| "–".to_string())
        )),
    ];

    frame.render_widget(Paragraph::new(left),  cols[0]);
    frame.render_widget(Paragraph::new(right), cols[1]);
}

fn detail_line<'a>(label: &'a str, value: Span<'a>) -> Line<'a> {
    Line::from(vec![
        Span::styled(format!("{:<14} ", label), Style::default().fg(Color::Gray)),
        value,
    ])
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() }
    else { format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>()) }
}

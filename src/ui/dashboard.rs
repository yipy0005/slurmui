use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

use crate::app::App;
use crate::slurm::JobState;
use super::{style_dim, style_header, style_selected, C_BAD, C_GOOD, C_WARN};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(36), Constraint::Min(0)])
        .split(area);

    render_overview(frame, app, cols[0]);
    render_active_jobs(frame, app, cols[1]);
}

// ─── Cluster overview (left pane) ────────────────────────────────────────────

fn render_overview(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Cluster Overview ")
        .borders(Borders::ALL)
        .border_style(style_dim());

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let total_nodes: u32 = app.partitions.iter().map(|p| p.total_nodes).sum();
    let alloc_nodes: u32 = app.partitions.iter().map(|p| p.alloc_nodes).sum();
    let idle_nodes: u32  = app.partitions.iter().map(|p| p.idle_nodes).sum();
    let down_nodes: u32  = app.partitions.iter().map(|p| p.other_nodes).sum();
    let total_cpus: u32  = app.partitions.iter().map(|p| p.total_cpus).sum();
    let idle_cpus: u32   = app.partitions.iter().map(|p| p.idle_cpus).sum();
    let active_jobs  = app.my_jobs.iter().filter(|j| j.state.is_active()).count();
    let pending_jobs = app.my_jobs.iter().filter(|j| j.state == JobState::Pending).count();

    let mut lines: Vec<Line> = vec![
        Line::from(vec![Span::styled(format!(" Nodes  {:>4} ", total_nodes), style_header())]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("●", Style::default().fg(C_GOOD)),
            Span::raw(format!(" Idle      {:>4}  ({:.0}%)", idle_nodes, pct(idle_nodes, total_nodes))),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("●", Style::default().fg(C_WARN)),
            Span::raw(format!(" Allocated {:>4}  ({:.0}%)", alloc_nodes, pct(alloc_nodes, total_nodes))),
        ]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("●", Style::default().fg(C_BAD)),
            Span::raw(format!(" Down      {:>4}  ({:.0}%)", down_nodes, pct(down_nodes, total_nodes))),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(format!(" CPUs   {:>4} total ", total_cpus), style_header())]),
        Line::from(format!("   {:>4} idle  ({:.0}%)", idle_cpus, pct(idle_cpus, total_cpus))),
        Line::from(""),
        Line::from(vec![Span::styled(" Your Jobs", style_header())]),
        Line::from(format!("   {:>3} active  {:>3} pending", active_jobs, pending_jobs)),
        Line::from(""),
        Line::from(vec![Span::styled(" Partitions", style_header())]),
    ];

    for p in &app.partitions {
        let util  = p.utilisation();
        let bar   = gauge_bar(util, 16);
        let color = if util > 0.9 { C_BAD } else if util > 0.6 { C_WARN } else { C_GOOD };
        lines.push(Line::from(vec![
            Span::raw(format!("  {:<8} ", p.name)),
            Span::styled(bar, Style::default().fg(color)),
            Span::raw(format!(" {:.0}%", util * 100.0)),
        ]));
    }

    frame.render_widget(Paragraph::new(lines), inner);
}

fn pct(a: u32, b: u32) -> f64 {
    if b == 0 { 0.0 } else { a as f64 / b as f64 * 100.0 }
}

fn gauge_bar(ratio: f64, width: usize) -> String {
    let filled = (ratio * width as f64).round() as usize;
    let filled = filled.min(width);
    format!("[{}{}]", "█".repeat(filled), "░".repeat(width - filled))
}

// ─── Active jobs (right pane) ─────────────────────────────────────────────────

fn render_active_jobs(frame: &mut Frame, app: &mut App, area: Rect) {
    let active: Vec<_> = app.my_jobs.iter().filter(|j| j.state.is_active()).collect();
    let title = format!(" Active Jobs ({}) ", active.len());

    let header = Row::new(["ID", "Name", "State", "Partition", "CPUs", "Mem", "Time Used"])
        .style(style_header())
        .height(1);

    let rows: Vec<Row> = active.iter().map(|job| {
        Row::new(vec![
            Cell::from(job.id.clone()),
            Cell::from(truncate(&job.name, 22)),
            Cell::from(Span::styled(
                job.state.label(),
                Style::default().fg(job.state.color()).add_modifier(Modifier::BOLD),
            )),
            Cell::from(job.partition.clone()),
            Cell::from(job.cpus.to_string()),
            Cell::from(job.memory.clone()),
            Cell::from(job.time_used.clone()),
        ])
    }).collect();

    let table = Table::new(rows, [
        Constraint::Length(9),
        Constraint::Min(18),
        Constraint::Length(10),
        Constraint::Length(10),
        Constraint::Length(5),
        Constraint::Length(7),
        Constraint::Length(10),
    ])
    .header(header)
    .block(Block::default().title(title).borders(Borders::ALL).border_style(style_dim()))
    .highlight_style(style_selected())
    .highlight_symbol("► ");

    frame.render_stateful_widget(table, area, &mut app.jobs_state.table_state);
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>())
    }
}

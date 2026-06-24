use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, List, ListItem, Row, Table},
    Frame,
};

use crate::app::App;
use super::{style_dim, style_header, style_selected, C_BAD, C_GOOD, C_WARN};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(area);

    render_partition_list(frame, app, chunks[0]);
    render_node_table(frame, app, chunks[1]);
}

// ─── Partition list ───────────────────────────────────────────────────────────

fn render_partition_list(frame: &mut Frame, app: &mut App, area: Rect) {
    let selected_name = app.cluster_state.selected_partition.clone();

    let items: Vec<ListItem> = app.partitions.iter().map(|p| {
        let util = p.utilisation();
        let bar = mini_bar(util, 10);
        let bar_color = if util > 0.9 { C_BAD } else if util > 0.6 { C_WARN } else { C_GOOD };
        let default_mark = if p.is_default { "*" } else { " " };

        ListItem::new(vec![
            Line::from(vec![
                Span::styled(
                    format!(" {}{:<10}", default_mark, p.name),
                    Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::raw("  "),
                Span::styled(bar, Style::default().fg(bar_color)),
                Span::styled(
                    format!(" {:.0}%", util * 100.0),
                    Style::default().fg(bar_color),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    format!("  {}/{} nodes  {} CPUs", p.alloc_nodes, p.total_nodes, p.total_cpus),
                    style_dim(),
                ),
            ]),
            Line::from(vec![
                Span::styled(format!("  Limit: {}  Mem: {}", p.time_limit, p.memory), style_dim()),
            ]),
            Line::from(""),
        ])
    }).collect();

    let title = match &selected_name {
        Some(n) => format!(" Partitions  [{}] ", n),
        None    => " Partitions  (Enter to filter) ".to_string(),
    };

    let list = List::new(items)
        .block(Block::default().title(title).borders(Borders::ALL).border_style(style_dim()))
        .highlight_style(
            Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("►");

    frame.render_stateful_widget(list, area, &mut app.cluster_state.partition_list);
}

fn mini_bar(ratio: f64, width: usize) -> String {
    let filled = (ratio * width as f64).round() as usize;
    let filled = filled.min(width);
    format!("[{}{}]", "█".repeat(filled), "░".repeat(width - filled))
}

// ─── Node table ───────────────────────────────────────────────────────────────

fn render_node_table(frame: &mut Frame, app: &mut App, area: Rect) {
    let visible: Vec<_> = app.visible_nodes().into_iter().cloned().collect();

    let filter_label = app.cluster_state.selected_partition
        .as_deref()
        .unwrap_or("all partitions");

    // Aggregate counts for header
    let total  = visible.len();
    let idle   = visible.iter().filter(|n| n.state == crate::slurm::NodeState::Idle).count();
    let alloc  = visible.iter().filter(|n| n.state == crate::slurm::NodeState::Allocated).count();
    let mixed  = visible.iter().filter(|n| n.state == crate::slurm::NodeState::Mixed).count();
    let down   = visible.iter().filter(|n| {
        matches!(n.state, crate::slurm::NodeState::Down | crate::slurm::NodeState::Draining | crate::slurm::NodeState::Drained)
    }).count();

    let title = format!(
        " Nodes ({})  partition: {}  │  idle {}  alloc {}  mixed {}  down {} ",
        total, filter_label, idle, alloc, mixed, down
    );

    let header = Row::new(["  Node", "State", "CPUs", "Memory", "Free Mem", "GRES", "Partitions", "Reason"])
        .style(style_header())
        .height(1);

    let rows: Vec<Row> = visible.iter().map(|node| {
        let mem_gb  = node.memory_mb / 1024;
        let free_gb = node.memory_free_mb / 1024;
        let free_style = if node.memory_free_mb < 1024 {
            Style::default().fg(C_BAD)
        } else if node.memory_free_mb < node.memory_mb / 4 {
            Style::default().fg(C_WARN)
        } else {
            Style::default().fg(C_GOOD)
        };

        Row::new(vec![
            Cell::from(format!("  {}", node.name)),
            Cell::from(Span::styled(
                format!("{:<8}", node.state.label()),
                Style::default().fg(node.state.color()).add_modifier(Modifier::BOLD),
            )),
            Cell::from(format!("{}", node.cpus)),
            Cell::from(format!("{}G", mem_gb)),
            Cell::from(Span::styled(format!("{}G", free_gb), free_style)),
            Cell::from(truncate(&node.gres, 16)),
            Cell::from(node.partitions.join(",")),
            Cell::from(Span::styled(
                truncate(&node.reason, 20),
                if node.reason.is_empty() { style_dim() } else { Style::default().fg(Color::Yellow) },
            )),
        ])
    }).collect();

    let table = Table::new(rows, [
        Constraint::Length(12),  // name
        Constraint::Length(9),   // state
        Constraint::Length(6),   // cpus
        Constraint::Length(8),   // memory
        Constraint::Length(9),   // free mem
        Constraint::Length(17),  // gres
        Constraint::Length(14),  // partitions
        Constraint::Min(12),     // reason
    ])
    .header(header)
    .block(Block::default().title(title).borders(Borders::ALL).border_style(style_dim()))
    .highlight_style(style_selected())
    .highlight_symbol("►");

    frame.render_stateful_widget(table, area, &mut app.cluster_state.node_table);
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() }
    else { format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>()) }
}

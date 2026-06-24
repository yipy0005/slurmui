use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, SubmitStep};
use crate::slurm::JobType;
use super::{render_field, style_accent, style_dim, style_header, C_ACCENT, C_GOOD};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // step progress bar
            Constraint::Min(0),    // step content
        ])
        .split(area);

    render_progress(frame, &app.submit_state.step, chunks[0]);

    match app.submit_state.step {
        SubmitStep::JobType => render_step_jobtype(frame, app, chunks[1]),
        SubmitStep::Details => render_step_details(frame, app, chunks[1]),
        SubmitStep::Resources => render_step_resources(frame, app, chunks[1]),
        SubmitStep::Script => render_step_script(frame, app, chunks[1]),
        SubmitStep::Review => render_step_review(frame, app, chunks[1]),
    }
}

// ─── Progress indicator ───────────────────────────────────────────────────────

fn render_progress(frame: &mut Frame, step: &SubmitStep, area: Rect) {
    let steps = [
        ("1. Job Type", SubmitStep::JobType),
        ("2. Details", SubmitStep::Details),
        ("3. Resources", SubmitStep::Resources),
        ("4. Script", SubmitStep::Script),
        ("5. Review", SubmitStep::Review),
    ];

    let spans: Vec<Span> = steps.iter().enumerate().flat_map(|(i, (label, s))| {
        let style = if s == step {
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
        } else if step_index(step) > i {
            Style::default().fg(C_GOOD)
        } else {
            style_dim()
        };
        let mut v = vec![Span::styled(format!("  {}  ", label), style)];
        if i < steps.len() - 1 {
            v.push(Span::styled("›", style_dim()));
        }
        v
    }).collect();

    let block = Block::default()
        .title(" Submit a Job ")
        .borders(Borders::ALL)
        .border_style(style_accent());
    let para = Paragraph::new(Line::from(spans)).block(block);
    frame.render_widget(para, area);
}

fn step_index(step: &SubmitStep) -> usize {
    match step {
        SubmitStep::JobType => 0,
        SubmitStep::Details => 1,
        SubmitStep::Resources => 2,
        SubmitStep::Script => 3,
        SubmitStep::Review => 4,
    }
}

// ─── Step 1: Job Type ─────────────────────────────────────────────────────────

fn render_step_jobtype(frame: &mut Frame, app: &App, area: Rect) {
    let focused = app.submit_state.focused_field;

    let options = [
        ("Batch Job", "Submit a script that runs in the background. Use sbatch."),
        ("Interactive", "Get a live shell on a compute node. Outputs an salloc command."),
    ];

    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled("  What type of job would you like to run?", style_header())),
        Line::from(""),
    ];

    for (i, (label, desc)) in options.iter().enumerate() {
        let focused_here = focused == i;
        let radio = if focused_here { "◉" } else { "○" };
        let radio = if focused_here { "◉" } else { "○" };
        let label_style = if focused_here {
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        lines.push(Line::from(vec![
            Span::raw("    "),
            Span::styled(radio, label_style),
            Span::raw("  "),
            Span::styled(*label, label_style),
        ]));
        lines.push(Line::from(vec![
            Span::raw("       "),
            Span::styled(*desc, style_dim()),
        ]));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("  ↑↓ / j/k", style_accent()),
        Span::styled("  Select     ", style_dim()),
        Span::styled("  Enter / Space", style_accent()),
        Span::styled("  Confirm     ", style_dim()),
        Span::styled("  Esc", style_accent()),
        Span::styled("  Cancel", style_dim()),
    ]));

    let block = Block::default().borders(Borders::ALL).border_style(style_dim());
    let para = Paragraph::new(lines).block(block);
    frame.render_widget(para, area);
}

// ─── Step 2: Details ─────────────────────────────────────────────────────────

fn render_step_details(frame: &mut Frame, app: &App, area: Rect) {
    let f = app.submit_state.focused_field;
    let cfg = &app.submit_state.config;

    let outer = Block::default().borders(Borders::ALL).border_style(style_dim());
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // spacer
            Constraint::Length(3), // job name
            Constraint::Length(1), // spacer
            Constraint::Length(3), // partition
            Constraint::Length(1), // spacer
            Constraint::Length(3), // qos
            Constraint::Length(1), // spacer
            Constraint::Length(3), // account
            Constraint::Min(0),    // hints
        ])
        .split(inner);

    render_field(frame, "Job Name", &cfg.job_name, rows[1], f == 0);

    // Partition with available hint
    let part_hint = {
        let names = app.partition_names();
        if names.is_empty() { String::new() }
        else { format!("  Available: {}", names.join(", ")) }
    };
    render_field_with_hint(frame, "Partition", &cfg.partition, &part_hint, rows[3], f == 1);
    render_field(frame, "QOS (optional)", &cfg.qos, rows[5], f == 2);
    render_field(frame, "Account (optional)", &cfg.account, rows[7], f == 3);

    frame.render_widget(nav_hint("Tab/↑↓ Move  Enter Advance  Esc Back"), rows[8]);
}

fn render_field_with_hint(
    frame: &mut Frame,
    label: &str,
    value: &str,
    hint: &str,
    area: Rect,
    focused: bool,
) {
    if hint.is_empty() {
        render_field(frame, label, value, area, focused);
        return;
    }
    let split = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);
    render_field(frame, label, value, split[0], focused);
    let hint_para = Paragraph::new(Span::styled(hint, style_dim()))
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(hint_para, split[1]);
}

// ─── Step 3: Resources ───────────────────────────────────────────────────────

fn render_step_resources(frame: &mut Frame, app: &App, area: Rect) {
    let f = app.submit_state.focused_field;
    let cfg = &app.submit_state.config;

    let outer = Block::default().borders(Borders::ALL).border_style(style_dim());
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(3), // row 1
            Constraint::Length(1),
            Constraint::Length(3), // row 2
            Constraint::Length(1),
            Constraint::Length(3), // row 3 (gpus)
            Constraint::Length(1),
            Constraint::Length(4), // summary box
            Constraint::Min(0),    // hints
        ])
        .split(inner);

    // Row 1: nodes | cpus-per-task | tasks-per-node
    let r1 = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(33), Constraint::Percentage(33), Constraint::Percentage(34)])
        .split(rows[1]);
    render_field(frame, "Nodes", &cfg.num_nodes, r1[0], f == 0);
    render_field(frame, "CPUs per Task", &cfg.cpus_per_task, r1[1], f == 1);
    render_field(frame, "Tasks per Node", &cfg.tasks_per_node, r1[2], f == 2);

    // Row 2: memory | time limit
    let r2 = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(rows[3]);
    render_field(frame, "Memory (e.g. 16G, 8192M)", &cfg.memory, r2[0], f == 3);
    render_field(frame, "Time Limit (HH:MM:SS or D-HH:MM)", &cfg.time_limit, r2[1], f == 4);

    // Row 3: gpus | gpu type
    let r3 = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(rows[5]);
    render_field(frame, "GPUs (0 = none)", &cfg.gpus, r3[0], f == 5);
    render_field(frame, "GPU Type (optional, e.g. a100)", &cfg.gpu_type, r3[1], f == 6);

    // Summary box
    let gpus: u32 = cfg.gpus.parse().unwrap_or(0);
    let summary = format!(
        "  {} node(s) · {} CPU(s)/task · {} task(s)/node · {} memory · {} time limit{}",
        cfg.num_nodes, cfg.cpus_per_task, cfg.tasks_per_node, cfg.memory, cfg.time_limit,
        if gpus > 0 {
            if cfg.gpu_type.is_empty() { format!(" · {} GPU(s)", gpus) }
            else { format!(" · {} × {} GPU(s)", gpus, cfg.gpu_type) }
        } else { String::new() }
    );
    let summary_block = Block::default()
        .title(" Resource Summary ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(C_GOOD));
    let summary_para = Paragraph::new(summary)
        .block(summary_block)
        .wrap(Wrap { trim: true });
    frame.render_widget(summary_para, rows[7]);

    frame.render_widget(nav_hint("Tab/↑↓ Move  Enter Advance  Esc Back"), rows[8]);
}

// ─── Step 4: Script ───────────────────────────────────────────────────────────

fn render_step_script(frame: &mut Frame, app: &App, area: Rect) {
    let f = app.submit_state.focused_field;
    let cfg = &app.submit_state.config;

    let outer = Block::default().borders(Borders::ALL).border_style(style_dim());
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(5), // radio
            Constraint::Length(1),
            Constraint::Length(3), // script path or command
            Constraint::Min(0),
        ])
        .split(inner);

    // Radio: script file vs inline command
    let options = [
        ("Script File", "Path to an existing .sh script"),
        ("Inline Command", "Enter a command directly (e.g. python train.py)"),
    ];
    let mut radio_lines = vec![
        Line::from(Span::styled("  How do you want to specify the work?", style_header())),
        Line::from(""),
    ];
    for (i, (label, desc)) in options.iter().enumerate() {
        let selected = (i == 0) == cfg.use_script;
        let focused_here = f == 0 && selected || f == 0 && i == 0;
        let radio = if selected { "◉" } else { "○" };
        let style = if focused_here {
            Style::default().fg(C_ACCENT).add_modifier(Modifier::BOLD)
        } else if selected {
            Style::default().fg(Color::White)
        } else {
            style_dim()
        };
        radio_lines.push(Line::from(vec![
            Span::raw("    "),
            Span::styled(radio, style),
            Span::raw("  "),
            Span::styled(*label, style),
            Span::raw("  —  "),
            Span::styled(*desc, style_dim()),
        ]));
    }
    frame.render_widget(Paragraph::new(radio_lines), rows[1]);

    // Text field for script path or command
    if cfg.use_script {
        render_field(frame, "Script Path", &cfg.script_path, rows[3], f == 1);
    } else {
        render_field(frame, "Command", &cfg.command, rows[3], f == 2);
    }

    frame.render_widget(nav_hint("Space Toggle type  Tab/↑↓ Move  Enter Advance  Esc Back"), rows[4]);
}

// ─── Step 5: Review ───────────────────────────────────────────────────────────

fn render_step_review(frame: &mut Frame, app: &App, area: Rect) {
    let f = app.submit_state.focused_field;
    let cfg = &app.submit_state.config;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(5)])
        .split(area);

    // Script preview
    let script_lines: Vec<Line> = cfg.to_script_header().iter().map(|l| {
        if l.starts_with("#SBATCH") {
            Line::from(vec![
                Span::styled("#SBATCH ", Style::default().fg(Color::Cyan)),
                Span::styled(l[7..].trim().to_string(), Style::default().fg(Color::White)),
            ])
        } else if l.starts_with('#') {
            Line::from(Span::styled(l.clone(), Style::default().fg(Color::DarkGray)))
        } else {
            Line::from(Span::styled(l.clone(), Style::default().fg(Color::Green)))
        }
    }).collect();

    let preview = Paragraph::new(script_lines)
        .block(Block::default()
            .title(" Generated Script ")
            .borders(Borders::ALL)
            .border_style(style_dim()))
        .wrap(Wrap { trim: false });
    frame.render_widget(preview, chunks[0]);

    // Error banner if any
    if let Some(err) = &app.submit_state.error {
        let err_block = Block::default()
            .title(" Error ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red));
        let err_para = Paragraph::new(err.as_str()).block(err_block);
        frame.render_widget(err_para, chunks[1]);
        return;
    }

    // Action buttons
    let btn_submit = btn_span("[ Submit ]", f == 0, Color::Green);
    let btn_back   = btn_span("[ Back ]",   f == 1, Color::Yellow);
    let buttons = Line::from(vec![
        Span::raw("  "),
        btn_submit,
        Span::raw("    "),
        btn_back,
        Span::raw("    "),
        Span::styled("Enter / S to submit  Esc / B to go back", style_dim()),
    ]);
    let actions = Paragraph::new(vec![
        Line::from(""),
        buttons,
        Line::from(""),
    ])
    .block(Block::default().borders(Borders::ALL).border_style(style_dim()));
    frame.render_widget(actions, chunks[1]);
}

fn btn_span(label: &str, focused: bool, color: Color) -> Span<'static> {
    let label = label.to_string();
    if focused {
        Span::styled(label, Style::default().fg(color).add_modifier(Modifier::BOLD | Modifier::REVERSED))
    } else {
        Span::styled(label, Style::default().fg(color))
    }
}

fn nav_hint(text: &'static str) -> Paragraph<'static> {
    Paragraph::new(Line::from(vec![
        Span::raw("  "),
        Span::styled(text, style_dim()),
    ]))
}

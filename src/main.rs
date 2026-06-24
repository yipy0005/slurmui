mod app;
mod event;
mod slurm;
mod tui;
mod ui;

use anyhow::Result;
use clap::Parser;

use app::App;
use event::{next, Event};

/// Minimum squeue poll interval. squeue only talks to slurmctld (in-memory,
/// no database), so 1 s is perfectly safe — equivalent to `watch -n 1 squeue`.
const MIN_REFRESH_SECS: u64 = 1;

#[derive(Parser, Debug)]
#[command(
    name = "slurmui",
    about = "A friendly terminal UI for the Slurm workload manager",
    long_about = None
)]
struct Args {
    /// Use built-in mock data (no Slurm installation required)
    #[arg(long, short)]
    mock: bool,

    /// How often (in seconds) to poll squeue for job updates.
    /// Minimum: 1 s.  sinfo (cluster/node view) refreshes at most every 30 s.
    #[arg(long, default_value = "10")]
    refresh: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Clamp to the safe minimum and record whether we had to do so.
    let (refresh_secs, clamped) = if args.refresh < MIN_REFRESH_SECS {
        (MIN_REFRESH_SECS, true)
    } else {
        (args.refresh, false)
    };

    let mut app = App::new(args.mock, refresh_secs);
    let mut terminal = tui::init()?;

    // Show a one-time warning in the status bar if the user asked for
    // a dangerously short interval.
    if clamped {
        app.status = format!(
            "Warning: --refresh {} is below 1 s minimum — clamped to 1s",
            args.refresh
        );
    }

    // Draw the loading frame immediately so the user sees feedback right away.
    tui::draw(&mut terminal, &mut app)?;

    // Initial data load (jobs + cluster) before first draw.
    app.initial_load().await;

    // The UI poll timeout is shorter than the refresh interval so keyboard
    // input always feels instant.
    let tick_ms: u64 = 250;

    loop {
        tui::draw(&mut terminal, &mut app)?;

        match next(tick_ms)? {
            Event::Key(key) => {
                if app.handle_key(key).await {
                    break;
                }
            }
            Event::Tick => {
                app.on_tick().await;
            }
            Event::Resize(w, h) => {
                app.on_resize(w, h);
            }
            Event::Mouse(_) => {}
        }

        if app.should_quit {
            break;
        }
    }

    tui::restore(&mut terminal)?;
    Ok(())
}

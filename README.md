# slurmui

A friendly terminal UI for the [Slurm](https://slurm.schedmd.com/) workload manager. Stop memorising flags — navigate your HPC cluster from a single interactive screen.

Built with [Ratatui](https://ratatui.rs/) in Rust. Ships as a single static binary with no runtime dependencies.

---

## Features

| Tab | What you get |
|-----|-------------|
| **Dashboard** | Cluster-wide node counts (idle / allocated / down), CPU utilisation, partition bars, your active jobs at a glance |
| **My Jobs** | Live `squeue` table — colour-coded states, multi-select, cancel / hold / release with confirmation, expandable detail pane |
| **Submit** | 5-step guided wizard: job type → details → resources → script → review & submit. Generates the `#SBATCH` header for you. |
| **Cluster** | Partition list with utilisation bars; per-node status table (state, CPUs, memory, GRES, reason) |
| **Users** | Type any username to see their active jobs instantly |

**Safe by design**

- Connects only to `slurmctld` (the scheduler). **Never calls `sacct` or touches the Slurm accounting database.**
- Hard timeouts on every command: `squeue` 15 s, `sinfo` 20 s, `sbatch`/`scancel`/`scontrol` 15 s.
- `squeue` respects the `--refresh` interval (minimum 1 s). `sinfo` refreshes at most every 30 s regardless of your setting.
- All user-supplied values written into job scripts are control-character sanitised before submission.

---

## Installation

### Pre-built binary (Linux x86-64)

Download the latest static binary from the [Releases](https://github.com/yipy0005/slurmui/releases) page, or copy it directly to your HPC:

```bash
# on your local machine
scp slurmui user@login.hpc.example.com:~/slurmui
chmod +x ~/slurmui
```

The binary is statically linked (musl libc) — it runs on any x86-64 Linux system with no dependencies.

### Build from source

Requirements: [Rust](https://rustup.rs/) ≥ 1.75, [pixi](https://pixi.sh/) (optional, for reproducible builds).

```bash
git clone https://github.com/yipy0005/slurmui
cd slurmui

# Native build (run on the target machine)
cargo build --release
./target/release/slurmui

# Cross-compile for Linux x86-64 from macOS (requires zig)
pixi run cargo install cargo-zigbuild
pixi run rustup target add x86_64-unknown-linux-musl
pixi run cargo zigbuild --release --target x86_64-unknown-linux-musl
# binary: target/x86_64-unknown-linux-musl/release/slurmui
```

---

## Usage

```bash
# Default — poll squeue every 10 s
./slurmui

# 1-second updates (great for watching a pending job start)
./slurmui --refresh 1

# Demo mode — no Slurm installation required
./slurmui --mock

# All options
./slurmui --help
```

### Options

| Flag | Default | Description |
|------|---------|-------------|
| `--refresh <secs>` | `10` | How often to poll `squeue`. Minimum: 1 s. `sinfo` always ≤ 30 s regardless. |
| `--mock` | off | Use built-in sample data. Useful for testing or demos without a cluster. |

---

## Key bindings

### Global

| Key | Action |
|-----|--------|
| `1` – `5` | Switch to tab (Dashboard / My Jobs / Submit / Cluster / Users) |
| `Tab` / `Shift-Tab` | Cycle tabs forward / backward |
| `r` | Refresh jobs and cluster data immediately |
| `?` | Toggle help overlay |
| `q` / `Ctrl-C` | Quit |

### My Jobs tab

| Key | Action |
|-----|--------|
| `↑` / `↓` or `j` / `k` | Navigate job list |
| `Enter` | Toggle detail pane for selected job |
| `Space` | Mark / unmark job for batch action |
| `a` | Mark all active jobs (press again to clear) |
| `c` | Cancel selected / marked job(s) — shows confirmation |
| `h` | Hold selected / marked job(s) |
| `l` | Release selected / marked job(s) |
| `s` | Go to Submit tab |

All destructive actions (cancel) require pressing `y` to confirm. Any other key dismisses the popup without acting.

### Submit wizard

| Key | Action |
|-----|--------|
| `Tab` / `↑↓` | Move between fields |
| `Enter` | Confirm field / advance to next step |
| `Esc` | Go back one step |
| `Space` | Toggle radio options (job type, script mode) |

### Cluster tab

| Key | Action |
|-----|--------|
| `↑` / `↓` or `j` / `k` | Select partition |
| `Enter` | Filter node list to selected partition |
| `Esc` | Clear partition filter |
| `Tab` | Shift focus between partition list and node table |

### Users tab

| Key | Action |
|-----|--------|
| Type username | Fills the search box |
| `Enter` | Search and display that user's active jobs |
| `Esc` | Unfocus search box, move to results |
| `/` or `i` | Re-focus search box |
| `↑↓` / `j` / `k` | Navigate results |

---

## Architecture

```
src/
├── main.rs              # Entry point, event loop (250 ms tick)
├── app.rs               # App state, per-source refresh schedule, key handlers
├── event.rs             # Crossterm event wrapper
├── tui.rs               # Terminal init / cleanup
├── slurm/
│   ├── mod.rs           # Types (Job, Node, Partition, SubmitConfig) + SlurmClient
│   ├── jobs.rs          # squeue integration (15 s timeout)
│   ├── cluster.rs       # sinfo integration (20 s timeout)
│   └── submit.rs        # sbatch, scancel, scontrol (15 s timeout each)
└── ui/
    ├── mod.rs           # Root renderer, tab bar, status bar, help overlay, popups
    ├── dashboard.rs     # Dashboard tab
    ├── jobs.rs          # My Jobs tab
    ├── submit.rs        # Submit wizard
    ├── cluster.rs       # Cluster tab
    └── users.rs         # Users tab
```

### Refresh schedule

| Data source | Trigger | Minimum interval |
|-------------|---------|-----------------|
| `squeue` (jobs) | Auto-tick | User's `--refresh` (≥ 1 s) |
| `sinfo` (partitions + nodes) | Auto-tick | 30 s |
| Manual `r` | Explicit | Immediate (jobs + cluster) |

No background threads. The single tokio event loop yields between ticks so the UI stays responsive even during a slow `squeue` call.

---

## Slurm compatibility

- Tested against Slurm 23 – 26.
- Uses `--format` / `--parsable2` text output (not `--json`) for broad version compatibility.
- `squeue` format string uses field-width caps (`%.18i`, `%.64j`, …) to prevent pipe-character collisions in job names.
- Does not use `sacct`, `sreport`, or any command that contacts `slurmdbd`.

---

## docs/

The `docs/` directory contains all 128 pages of the [Slurm 26.05 documentation](https://slurm.schedmd.com/documentation.html) scraped as Markdown files. Useful for offline reference or as a context source for AI-assisted HPC work.

---

## License

MIT — see [LICENSE](LICENSE).

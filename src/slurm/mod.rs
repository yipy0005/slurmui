pub mod cluster;
pub mod jobs;
pub mod submit;

use anyhow::Result;
use chrono::{DateTime, Utc};
use ratatui::style::Color;

// ─── Job types ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum JobState {
    Running,
    Pending,
    Completing,
    Completed,
    Failed,
    Cancelled,
    Timeout,
    NodeFail,
    Preempted,
    Suspended,
    Unknown(String),
}

impl JobState {
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_uppercase().as_str() {
            "RUNNING" | "R" => Self::Running,
            "PENDING" | "PD" => Self::Pending,
            "COMPLETING" | "CG" => Self::Completing,
            "COMPLETED" | "CD" => Self::Completed,
            "FAILED" | "F" => Self::Failed,
            "CANCELLED" | "CA" => Self::Cancelled,
            "TIMEOUT" | "TO" => Self::Timeout,
            "NODE_FAIL" | "NF" => Self::NodeFail,
            "PREEMPTED" | "PR" => Self::Preempted,
            "SUSPENDED" | "S" => Self::Suspended,
            other => Self::Unknown(other.to_string()),
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Running => "RUNNING",
            Self::Pending => "PENDING",
            Self::Completing => "COMPLETING",
            Self::Completed => "COMPLETED",
            Self::Failed => "FAILED",
            Self::Cancelled => "CANCELLED",
            Self::Timeout => "TIMEOUT",
            Self::NodeFail => "NODE_FAIL",
            Self::Preempted => "PREEMPTED",
            Self::Suspended => "SUSPENDED",
            Self::Unknown(s) => s.as_str(),
        }
    }

    pub fn color(&self) -> Color {
        match self {
            Self::Running    => Color::Green,
            Self::Pending    => Color::Yellow,
            Self::Completing => Color::Cyan,
            Self::Completed  => Color::Cyan,
            Self::Failed     => Color::Red,
            Self::Cancelled  => Color::Gray,    // gray — neutral, already gone
            Self::Timeout    => Color::Red,
            Self::NodeFail   => Color::Red,
            Self::Preempted  => Color::Magenta,
            Self::Suspended  => Color::Yellow,
            Self::Unknown(_) => Color::Gray,
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(self, Self::Running | Self::Pending | Self::Completing | Self::Suspended)
    }
}

#[derive(Debug, Clone)]
pub struct Job {
    pub id: String,
    pub name: String,
    pub state: JobState,
    pub partition: String,
    pub cpus: u32,
    pub memory: String,
    pub time_limit: String,
    pub time_used: String,
    pub user: String,
    pub reason: String,
    pub qos: String,
    pub account: String,
    pub nodes: String,
    pub num_nodes: u32,
    pub gres: String,
    pub submit_time: Option<DateTime<Utc>>,
    pub start_time: Option<DateTime<Utc>>,
    pub work_dir: String,
    pub command: String,
}

impl Job {
    pub fn empty() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            state: JobState::Unknown(String::new()),
            partition: String::new(),
            cpus: 0,
            memory: String::new(),
            time_limit: String::new(),
            time_used: String::new(),
            user: String::new(),
            reason: String::new(),
            qos: String::new(),
            account: String::new(),
            nodes: String::new(),
            num_nodes: 0,
            gres: String::new(),
            submit_time: None,
            start_time: None,
            work_dir: String::new(),
            command: String::new(),
        }
    }
}

// ─── Cluster types ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum NodeState {
    Idle,
    Allocated,
    Mixed,
    Down,
    Draining,
    Drained,
    Unknown(String),
}

impl NodeState {
    pub fn from_str(s: &str) -> Self {
        let base = s.trim().to_uppercase();
        let base = base.trim_end_matches('*').trim_end_matches('~').trim_end_matches('#');
        match base {
            "IDLE" => Self::Idle,
            "ALLOCATED" | "ALLOC" => Self::Allocated,
            "MIXED" => Self::Mixed,
            "DOWN" => Self::Down,
            "DRAINING" => Self::Draining,
            "DRAINED" => Self::Drained,
            other => Self::Unknown(other.to_string()),
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Idle => "idle",
            Self::Allocated => "alloc",
            Self::Mixed => "mixed",
            Self::Down => "down",
            Self::Draining => "drain",
            Self::Drained => "drained",
            Self::Unknown(s) => s.as_str(),
        }
    }

    pub fn color(&self) -> Color {
        match self {
            Self::Idle      => Color::Green,
            Self::Allocated => Color::Yellow,
            Self::Mixed     => Color::Cyan,
            Self::Down      => Color::Red,
            Self::Draining  => Color::Magenta,
            Self::Drained   => Color::Gray,
            Self::Unknown(_)=> Color::Gray,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub state: NodeState,
    pub cpus: u32,
    pub cpus_load: f32,
    pub memory_mb: u64,
    pub memory_free_mb: u64,
    pub partitions: Vec<String>,
    pub features: String,
    pub gres: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct Partition {
    pub name: String,
    pub state: String,
    pub is_default: bool,
    pub total_nodes: u32,
    pub idle_nodes: u32,
    pub alloc_nodes: u32,
    pub other_nodes: u32,
    pub total_cpus: u32,
    pub idle_cpus: u32,
    pub alloc_cpus: u32,
    pub time_limit: String,
    pub memory: String,
    pub gres: String,
}

impl Partition {
    /// Utilisation as 0.0–1.0
    pub fn utilisation(&self) -> f64 {
        if self.total_nodes == 0 {
            return 0.0;
        }
        self.alloc_nodes as f64 / self.total_nodes as f64
    }
}

// ─── Submit types ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum JobType {
    Batch,
    Interactive,
}

#[derive(Debug, Clone)]
pub struct SubmitConfig {
    pub job_type: JobType,
    pub job_name: String,
    pub partition: String,
    pub qos: String,
    pub account: String,
    pub num_nodes: String,
    pub tasks_per_node: String,
    pub cpus_per_task: String,
    pub memory: String,
    pub time_limit: String,
    pub gpus: String,
    pub gpu_type: String,
    pub use_script: bool,
    pub script_path: String,
    pub command: String,
}

impl Default for SubmitConfig {
    fn default() -> Self {
        Self {
            job_type: JobType::Batch,
            job_name: String::from("my_job"),
            partition: String::new(),
            qos: String::new(),
            account: String::new(),
            num_nodes: String::from("1"),
            tasks_per_node: String::from("1"),
            cpus_per_task: String::from("1"),
            memory: String::from("4G"),
            time_limit: String::from("01:00:00"),
            gpus: String::from("0"),
            gpu_type: String::new(),
            use_script: true,
            script_path: String::new(),
            command: String::new(),
        }
    }
}

impl SubmitConfig {
    /// Generate the #SBATCH header lines.
    /// All user-supplied values are sanitised: newlines and control characters
    /// are stripped to prevent script injection via crafted field values.
    pub fn to_script_header(&self) -> Vec<String> {
        // Strip any character that could break out of a #SBATCH directive line.
        let clean = |s: &str| -> String {
            s.chars().filter(|c| *c != '\n' && *c != '\r' && !c.is_control()).collect()
        };

        let mut lines = vec!["#!/bin/bash".to_string()];
        lines.push(format!("#SBATCH --job-name={}", clean(&self.job_name)));
        if !self.partition.is_empty() {
            lines.push(format!("#SBATCH --partition={}", clean(&self.partition)));
        }
        if !self.account.is_empty() {
            lines.push(format!("#SBATCH --account={}", clean(&self.account)));
        }
        if !self.qos.is_empty() {
            lines.push(format!("#SBATCH --qos={}", clean(&self.qos)));
        }
        lines.push(format!("#SBATCH --nodes={}", clean(&self.num_nodes)));
        lines.push(format!("#SBATCH --ntasks-per-node={}", clean(&self.tasks_per_node)));
        lines.push(format!("#SBATCH --cpus-per-task={}", clean(&self.cpus_per_task)));
        if !self.memory.is_empty() {
            lines.push(format!("#SBATCH --mem={}", clean(&self.memory)));
        }
        lines.push(format!("#SBATCH --time={}", clean(&self.time_limit)));
        let gpus: u32 = self.gpus.parse().unwrap_or(0);
        if gpus > 0 {
            if self.gpu_type.is_empty() {
                lines.push(format!("#SBATCH --gres=gpu:{}", gpus));
            } else {
                lines.push(format!("#SBATCH --gres=gpu:{}:{}", clean(&self.gpu_type), gpus));
            }
        }
        lines.push("#SBATCH --output=%j.out".to_string());
        lines.push("#SBATCH --error=%j.err".to_string());
        lines.push(String::new());
        if !self.command.is_empty() {
            lines.push(clean(&self.command));
        }
        lines
    }
}

// ─── Client ───────────────────────────────────────────────────────────────────

/// Wraps all Slurm command invocations. Set `mock = true` for demo mode.
pub struct SlurmClient {
    pub mock: bool,
}

impl SlurmClient {
    pub fn new(mock: bool) -> Self {
        Self { mock }
    }

    /// Current username (used to scope squeue queries).
    pub fn current_user() -> String {
        std::env::var("USER")
            .or_else(|_| std::env::var("LOGNAME"))
            .unwrap_or_else(|_| "unknown".to_string())
    }

    pub async fn get_my_jobs(&self) -> Result<Vec<Job>> {
        if self.mock {
            return Ok(jobs::mock_jobs());
        }
        let user = Self::current_user();
        jobs::fetch_jobs(Some(&user)).await
    }

    /// Fetch jobs for a specific user. Empty username is rejected.
    pub async fn get_jobs_for_user(&self, user: &str) -> Result<Vec<Job>> {
        if user.trim().is_empty() {
            anyhow::bail!("username must not be empty");
        }
        if self.mock {
            return Ok(jobs::mock_jobs());
        }
        jobs::fetch_jobs(Some(user.trim())).await
    }
    pub async fn get_partitions(&self) -> Result<Vec<Partition>> {
        if self.mock {
            return Ok(cluster::mock_partitions());
        }
        cluster::fetch_partitions().await
    }

    pub async fn get_nodes(&self) -> Result<Vec<Node>> {
        if self.mock {
            return Ok(cluster::mock_nodes());
        }
        cluster::fetch_nodes().await
    }

    pub async fn cancel_job(&self, job_id: &str) -> Result<()> {
        if self.mock {
            return Ok(());
        }
        submit::cancel_job(job_id).await
    }

    pub async fn hold_job(&self, job_id: &str) -> Result<()> {
        if self.mock {
            return Ok(());
        }
        submit::hold_job(job_id).await
    }

    pub async fn release_job(&self, job_id: &str) -> Result<()> {
        if self.mock {
            return Ok(());
        }
        submit::release_job(job_id).await
    }

    pub async fn submit_batch(&self, config: &SubmitConfig) -> Result<String> {
        if self.mock {
            return Ok("Submitted batch job 99999 (mock)".to_string());
        }
        submit::submit_batch(config).await
    }

    pub async fn start_interactive(&self, config: &SubmitConfig) -> Result<String> {
        if self.mock {
            return Ok("salloc command printed (mock)".to_string());
        }
        submit::build_salloc_command(config)
    }
}

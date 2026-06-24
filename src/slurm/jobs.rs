use anyhow::{Context, Result};
use tokio::process::Command;
use tokio::time::{timeout, Duration};

use super::{Job, JobState};

/// Hard limit on how long any squeue call may take.
/// If the controller doesn't respond in time the error is surfaced in the UI.
const SQUEUE_TIMEOUT: Duration = Duration::from_secs(15);

// Format string: fields separated by | so we can split reliably.
// Field widths are capped where the value could theoretically contain |
// (e.g. job names). %Z (workdir) and %o (command) are excluded — those
// fields frequently contain | and would corrupt the parse.
const FMT: &str = "%.18i|%.64j|%T|%.20P|%C|%m|%l|%M|%.20u|%r|%q|%a|%N|%D|%b";

pub async fn fetch_jobs(user: Option<&str>) -> Result<Vec<Job>> {
    let mut cmd = Command::new("squeue");
    cmd.args(["--noheader", &format!("--format={FMT}")]);
    if let Some(u) = user {
        cmd.args(["--user", u]);
    }
    let out = timeout(SQUEUE_TIMEOUT, cmd.output())
        .await
        .map_err(|_| anyhow::anyhow!("squeue timed out after {}s — is the Slurm controller responding?", SQUEUE_TIMEOUT.as_secs()))?
        .context("squeue not found")?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    Ok(parse_jobs(&stdout))
}

fn parse_jobs(stdout: &str) -> Vec<Job> {
    stdout
        .lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.splitn(15, '|').collect();
            if f.len() < 15 {
                return None;
            }
            let num_nodes = f[13].trim().parse::<u32>().unwrap_or(0);
            Some(Job {
                id: f[0].trim().to_string(),
                name: f[1].trim().to_string(),
                state: JobState::from_str(f[2]),
                partition: f[3].trim().to_string(),
                cpus: f[4].trim().parse().unwrap_or(0),
                memory: f[5].trim().to_string(),
                time_limit: f[6].trim().to_string(),
                time_used: f[7].trim().to_string(),
                user: f[8].trim().to_string(),
                reason: f[9].trim().to_string(),
                qos: f[10].trim().to_string(),
                account: f[11].trim().to_string(),
                nodes: f[12].trim().to_string(),
                num_nodes,
                gres: f[14].trim().to_string(),
                start_time: None,
                submit_time: None,
                work_dir: String::new(),  // excluded — can contain | which corrupts parsing
                command: String::new(),   // excluded — same reason
            })
        })
        .collect()
}

// ─── Mock data ────────────────────────────────────────────────────────────────

pub fn mock_jobs() -> Vec<Job> {
    vec![
        Job {
            id: "100001".into(),
            name: "train_resnet".into(),
            state: JobState::Running,
            partition: "gpu".into(),
            cpus: 8,
            memory: "32G".into(),
            time_limit: "4:00:00".into(),
            time_used: "1:23:45".into(),
            user: "demo".into(),
            reason: String::new(),
            qos: "normal".into(),
            account: "research".into(),
            nodes: "gpu01".into(),
            num_nodes: 1,
            gres: "gpu:a100:2".into(),
            start_time: None,
            submit_time: None,
            work_dir: "/home/demo/experiments".into(),
            command: "/home/demo/jobs/train.sh".into(),
        },
        Job {
            id: "100002".into(),
            name: "eval_job".into(),
            state: JobState::Pending,
            partition: "gpu".into(),
            cpus: 4,
            memory: "16G".into(),
            time_limit: "2:00:00".into(),
            time_used: "0:00:00".into(),
            user: "demo".into(),
            reason: "Resources".into(),
            qos: "normal".into(),
            account: "research".into(),
            nodes: String::new(),
            num_nodes: 1,
            gres: "gpu:a100:1".into(),
            start_time: None,
            submit_time: None,
            work_dir: "/home/demo/experiments".into(),
            command: "/home/demo/jobs/eval.sh".into(),
        },
        Job {
            id: "100003".into(),
            name: "data_preprocess".into(),
            state: JobState::Running,
            partition: "cpu".into(),
            cpus: 16,
            memory: "64G".into(),
            time_limit: "8:00:00".into(),
            time_used: "0:42:11".into(),
            user: "demo".into(),
            reason: String::new(),
            qos: "normal".into(),
            account: "research".into(),
            nodes: "cpu03".into(),
            num_nodes: 1,
            gres: "N/A".into(),
            start_time: None,
            submit_time: None,
            work_dir: "/scratch/demo/data".into(),
            command: "/home/demo/jobs/preprocess.sh".into(),
        },
        Job {
            id: "100004".into(),
            name: "hyperparameter_sweep".into(),
            state: JobState::Pending,
            partition: "gpu".into(),
            cpus: 4,
            memory: "8G".into(),
            time_limit: "1:00:00".into(),
            time_used: "0:00:00".into(),
            user: "demo".into(),
            reason: "Priority".into(),
            qos: "low".into(),
            account: "research".into(),
            nodes: String::new(),
            num_nodes: 1,
            gres: "gpu:1".into(),
            start_time: None,
            submit_time: None,
            work_dir: "/home/demo/sweep".into(),
            command: "python sweep.py".into(),
        },
        Job {
            id: "100005".into(),
            name: "checkpoint_backup".into(),
            state: JobState::Completed,
            partition: "cpu".into(),
            cpus: 2,
            memory: "4G".into(),
            time_limit: "0:30:00".into(),
            time_used: "0:08:34".into(),
            user: "demo".into(),
            reason: String::new(),
            qos: "normal".into(),
            account: "research".into(),
            nodes: "cpu01".into(),
            num_nodes: 1,
            gres: "N/A".into(),
            start_time: None,
            submit_time: None,
            work_dir: "/scratch/demo".into(),
            command: "/home/demo/jobs/backup.sh".into(),
        },
    ]
}

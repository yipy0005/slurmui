use anyhow::{Context, Result};
use tokio::process::Command;
use tokio::time::{timeout, Duration};

use super::{Node, NodeState, Partition};

const SINFO_TIMEOUT: Duration = Duration::from_secs(20);

pub async fn fetch_partitions() -> Result<Vec<Partition>> {
    let out = timeout(
        SINFO_TIMEOUT,
        Command::new("sinfo")
            .args(["--noheader", "--format=%P|%a|%l|%D|%F|%C|%m|%G"])
            .output(),
    )
    .await
    .map_err(|_| anyhow::anyhow!("sinfo timed out after {}s", SINFO_TIMEOUT.as_secs()))?
    .context("sinfo not found")?;

    let stdout = String::from_utf8_lossy(&out.stdout);
    Ok(parse_partitions(&stdout))
}

fn parse_partitions(stdout: &str) -> Vec<Partition> {
    stdout
        .lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.splitn(8, '|').collect();
            if f.len() < 8 {
                return None;
            }
            let raw_name = f[0].trim();
            let is_default = raw_name.ends_with('*');
            let name = raw_name.trim_end_matches('*').to_string();
            let (alloc_nodes, idle_nodes, other_nodes, total_nodes) = parse_aioo(f[4]);
            let (alloc_cpus, idle_cpus, _, _) = parse_aioo(f[5]);
            Some(Partition {
                name,
                state: f[1].trim().to_string(),
                is_default,
                total_nodes,
                idle_nodes,
                alloc_nodes,
                other_nodes,
                total_cpus: alloc_cpus + idle_cpus,
                idle_cpus,
                alloc_cpus,
                time_limit: f[2].trim().to_string(),
                memory: f[6].trim().to_string(),
                gres: f[7].trim().to_string(),
            })
        })
        .collect()
}

fn parse_aioo(s: &str) -> (u32, u32, u32, u32) {
    let parts: Vec<u32> = s.trim().split('/').map(|p| p.parse().unwrap_or(0)).collect();
    match parts.as_slice() {
        [a, i, o, t] => (*a, *i, *o, *t),
        [a, i, t]    => (*a, *i, 0, *t),
        _            => (0, 0, 0, 0),
    }
}

pub async fn fetch_nodes() -> Result<Vec<Node>> {
    let out = timeout(
        SINFO_TIMEOUT,
        Command::new("sinfo")
            .args(["--noheader", "--format=%n|%T|%C|%m|%e|%f|%G|%E|%P", "-N"])
            .output(),
    )
    .await
    .map_err(|_| anyhow::anyhow!("sinfo -N timed out after {}s", SINFO_TIMEOUT.as_secs()))?
    .context("sinfo not found")?;

    let stdout = String::from_utf8_lossy(&out.stdout);
    Ok(parse_nodes(&stdout))
}

fn parse_nodes(stdout: &str) -> Vec<Node> {
    stdout
        .lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.splitn(9, '|').collect();
            if f.len() < 9 { return None; }
            let (alloc_cpus, _, _, total_cpus) = parse_aioo(f[2]);
            let memory_mb: u64 = f[3].trim().parse().unwrap_or(0);
            let memory_free_mb: u64 = f[4].trim().parse().unwrap_or(0);
            let cpu_load = if total_cpus > 0 { alloc_cpus as f32 / total_cpus as f32 } else { 0.0 };
            Some(Node {
                name: f[0].trim().to_string(),
                state: NodeState::from_str(f[1]),
                cpus: total_cpus,
                cpus_load: cpu_load,
                memory_mb,
                memory_free_mb,
                partitions: f[8].trim().split(',')
                    .map(|s| s.trim_end_matches('*').to_string())
                    .collect(),
                features: f[5].trim().to_string(),
                gres: f[6].trim().to_string(),
                reason: f[7].trim().to_string(),
            })
        })
        .collect()
}

// ─── Mock data ────────────────────────────────────────────────────────────────

pub fn mock_partitions() -> Vec<Partition> {
    vec![
        Partition { name: "gpu".into(), state: "up".into(), is_default: false,
            total_nodes: 32, idle_nodes: 8, alloc_nodes: 22, other_nodes: 2,
            total_cpus: 512, idle_cpus: 128, alloc_cpus: 352,
            time_limit: "2-00:00:00".into(), memory: "256G".into(), gres: "gpu:a100:4".into() },
        Partition { name: "cpu".into(), state: "up".into(), is_default: true,
            total_nodes: 64, idle_nodes: 30, alloc_nodes: 28, other_nodes: 6,
            total_cpus: 4096, idle_cpus: 1920, alloc_cpus: 1792,
            time_limit: "7-00:00:00".into(), memory: "128G".into(), gres: "(null)".into() },
        Partition { name: "bigmem".into(), state: "up".into(), is_default: false,
            total_nodes: 8, idle_nodes: 5, alloc_nodes: 3, other_nodes: 0,
            total_cpus: 256, idle_cpus: 160, alloc_cpus: 96,
            time_limit: "3-00:00:00".into(), memory: "2T".into(), gres: "(null)".into() },
        Partition { name: "debug".into(), state: "up".into(), is_default: false,
            total_nodes: 4, idle_nodes: 4, alloc_nodes: 0, other_nodes: 0,
            total_cpus: 64, idle_cpus: 64, alloc_cpus: 0,
            time_limit: "0:30:00".into(), memory: "64G".into(), gres: "(null)".into() },
    ]
}

pub fn mock_nodes() -> Vec<Node> {
    let states = [NodeState::Allocated, NodeState::Idle, NodeState::Mixed, NodeState::Down,
                  NodeState::Allocated, NodeState::Allocated, NodeState::Idle, NodeState::Mixed];
    let mut nodes = Vec::new();
    for i in 0..32u32 {
        let state = states[(i as usize) % states.len()].clone();
        let down = state == NodeState::Down;
        nodes.push(Node {
            name: format!("gpu{:02}", i + 1), state,
            cpus: 16, cpus_load: if down { 0.0 } else { 0.85 },
            memory_mb: 262144, memory_free_mb: if down { 262144 } else { 32768 },
            partitions: vec!["gpu".into()], features: "a100,nvlink".into(),
            gres: "gpu:a100:4".into(),
            reason: if down { "Hardware failure".into() } else { String::new() },
        });
    }
    for i in 0..64u32 {
        let state = if i < 28 { NodeState::Allocated } else if i < 58 { NodeState::Idle } else { NodeState::Down };
        let down = matches!(state, NodeState::Down);
        nodes.push(Node {
            name: format!("cpu{:03}", i + 1), state,
            cpus: 64, cpus_load: if down { 0.0 } else { 0.9 },
            memory_mb: 131072, memory_free_mb: if down { 131072 } else { 16384 },
            partitions: vec!["cpu".into()], features: "avx512".into(),
            gres: "(null)".into(),
            reason: if down { "maintenance".into() } else { String::new() },
        });
    }
    nodes
}

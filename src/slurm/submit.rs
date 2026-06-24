use anyhow::{bail, Context, Result};
use std::io::Write;
use tempfile::NamedTempFile;
use tokio::process::Command;
use tokio::time::{timeout, Duration};

use super::SubmitConfig;

const ACTION_TIMEOUT: Duration = Duration::from_secs(15);

pub async fn submit_batch(config: &SubmitConfig) -> Result<String> {
    if config.use_script && !config.script_path.is_empty() {
        let out = timeout(ACTION_TIMEOUT,
            Command::new("sbatch").arg(&config.script_path).output()
        )
        .await
        .map_err(|_| anyhow::anyhow!("sbatch timed out"))?
        .context("sbatch not found")?;

        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return if out.status.success() { Ok(stdout) } else { bail!("sbatch failed: {}", stderr) };
    }

    let script = config.to_script_header().join("\n");
    let mut tmp = NamedTempFile::new().context("could not create temp file")?;
    tmp.write_all(script.as_bytes()).context("could not write temp script")?;
    let path = tmp.path().to_owned();

    let out = timeout(ACTION_TIMEOUT,
        Command::new("sbatch").arg(&path).output()
    )
    .await
    .map_err(|_| anyhow::anyhow!("sbatch timed out"))?
    .context("sbatch not found")?;
    drop(tmp);

    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() { Ok(stdout) } else { bail!("sbatch failed: {}", stderr) }
}

pub fn build_salloc_command(config: &SubmitConfig) -> Result<String> {
    let mut parts = vec!["salloc".to_string()];
    parts.push(format!("--job-name={}", config.job_name));
    if !config.partition.is_empty()  { parts.push(format!("--partition={}", config.partition)); }
    if !config.account.is_empty()    { parts.push(format!("--account={}", config.account)); }
    if !config.qos.is_empty()        { parts.push(format!("--qos={}", config.qos)); }
    parts.push(format!("--nodes={}", config.num_nodes));
    parts.push(format!("--ntasks-per-node={}", config.tasks_per_node));
    parts.push(format!("--cpus-per-task={}", config.cpus_per_task));
    if !config.memory.is_empty()     { parts.push(format!("--mem={}", config.memory)); }
    parts.push(format!("--time={}", config.time_limit));
    let gpus: u32 = config.gpus.parse().unwrap_or(0);
    if gpus > 0 {
        if config.gpu_type.is_empty() { parts.push(format!("--gres=gpu:{}", gpus)); }
        else { parts.push(format!("--gres=gpu:{}:{}", config.gpu_type, gpus)); }
    }
    Ok(parts.join(" \\\n  "))
}

pub async fn cancel_job(job_id: &str) -> Result<()> {
    let out = timeout(ACTION_TIMEOUT,
        Command::new("scancel").arg(job_id).output()
    )
    .await
    .map_err(|_| anyhow::anyhow!("scancel timed out"))?
    .context("scancel not found")?;

    if out.status.success() { Ok(()) }
    else { bail!("scancel failed: {}", String::from_utf8_lossy(&out.stderr).trim()) }
}

pub async fn hold_job(job_id: &str) -> Result<()> {
    let out = timeout(ACTION_TIMEOUT,
        Command::new("scontrol").args(["hold", job_id]).output()
    )
    .await
    .map_err(|_| anyhow::anyhow!("scontrol hold timed out"))?
    .context("scontrol not found")?;

    if out.status.success() { Ok(()) }
    else { bail!("scontrol hold failed: {}", String::from_utf8_lossy(&out.stderr).trim()) }
}

pub async fn release_job(job_id: &str) -> Result<()> {
    let out = timeout(ACTION_TIMEOUT,
        Command::new("scontrol").args(["release", job_id]).output()
    )
    .await
    .map_err(|_| anyhow::anyhow!("scontrol release timed out"))?
    .context("scontrol not found")?;

    if out.status.success() { Ok(()) }
    else { bail!("scontrol release failed: {}", String::from_utf8_lossy(&out.stderr).trim()) }
}


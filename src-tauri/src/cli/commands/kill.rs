// Kill command handler - force kills all kepler processes immediately
use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use tracing::{info, warn};

/// Force kill all running kepler processes (except the current one) using SIGKILL
/// This is more aggressive than stop and should be used when processes are hanging
pub async fn handle_kill() -> Result<()> {
    let current_pid = std::process::id();
    info!(target: "kepler", "Force killing all kepler processes");

    // Find all kepler processes
    let processes = find_kepler_processes(current_pid)?;

    if processes.is_empty() {
        info!(target: "kepler", "No running kepler processes found");
        return Ok(());
    }

    info!(target: "kepler", count = processes.len(), "Found running kepler processes");
    for (pid, cmd) in &processes {
        info!(target: "kepler", pid = pid, command = %cmd, "Found process");
    }

    // Force kill processes immediately with SIGKILL
    let mut killed = 0;
    let mut failed = 0;

    for (pid, _) in &processes {
        if force_kill_process(*pid).is_ok() {
            killed += 1;
            info!(target: "kepler", pid = pid, "Force killed process");
        } else {
            failed += 1;
            warn!(target: "kepler", pid = pid, "Failed to force kill process");
        }
    }

    // Clean up PID files
    if let Ok(project_root) = find_project_root() {
        let pid_file = project_root.join(".kepler-dev.pid");
        if pid_file.exists() {
            if let Err(e) = fs::remove_file(&pid_file) {
                warn!(target: "kepler", error = %e, "Could not remove PID file");
            } else {
                info!(target: "kepler", "Cleaned up PID file");
            }
        }
    }

    if killed > 0 {
        info!(target: "kepler", count = killed, "Force killed processes");
    }
    if failed > 0 {
        warn!(target: "kepler", count = failed, "Processes could not be force killed");
    }

    Ok(())
}

/// Find all running kepler processes (excluding current PID)
fn find_kepler_processes(exclude_pid: u32) -> Result<Vec<(u32, String)>> {
    use std::process::Command;

    #[cfg(unix)]
    {
        let output = Command::new("ps")
            .args(&["-eo", "pid,comm,args"])
            .output()
            .context("Failed to run ps command")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut processes = Vec::new();

        for line in stdout.lines() {
            // Match kepler processes more broadly - check for "kepler" in the command
            // but exclude grep processes and the current process
            if line.contains("kepler") && !line.contains("grep") && !line.contains("ps ") {
                let parts: Vec<&str> = line.trim().split_whitespace().collect();
                if let Some(pid_str) = parts.get(0) {
                    if let Ok(pid) = pid_str.parse::<u32>() {
                        if pid != exclude_pid {
                            // Reconstruct the command (everything after PID and comm)
                            let cmd = if parts.len() > 2 {
                                parts[2..].join(" ")
                            } else {
                                "kepler".to_string()
                            };
                            processes.push((pid, cmd));
                        }
                    }
                }
            }
        }

        Ok(processes)
    }

    #[cfg(windows)]
    {
        let output = Command::new("tasklist")
            .args(&["/FO", "CSV", "/NH"])
            .output()
            .context("Failed to run tasklist command")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut processes = Vec::new();

        for line in stdout.lines() {
            if line.contains("kepler") {
                let parts: Vec<&str> = line.split(',').collect();
                if parts.len() >= 2 {
                    let pid_str = parts[1].trim_matches('"');
                    if let Ok(pid) = pid_str.parse::<u32>() {
                        if pid != exclude_pid {
                            let cmd = if parts.len() > 5 {
                                parts[5].trim_matches('"').to_string()
                            } else {
                                "kepler".to_string()
                            };
                            processes.push((pid, cmd));
                        }
                    }
                }
            }
        }

        Ok(processes)
    }
}

/// Force kill a process immediately with SIGKILL (no graceful shutdown)
/// Also kills the process group to ensure child processes are killed
fn force_kill_process(pid: u32) -> Result<()> {
    #[cfg(unix)]
    {
        use std::process::Command;

        // First, try to kill the process group (negative PID)
        // This ensures child processes are also killed
        let pgid_kill_cmd = format!("kill -KILL -{} 2>/dev/null || true", pid);
        let _ = Command::new("sh").arg("-c").arg(&pgid_kill_cmd).output();

        // Also kill the process directly
        let kill_cmd = format!("kill -KILL {} 2>/dev/null || true", pid);
        let _ = Command::new("sh").arg("-c").arg(&kill_cmd).output();

        // Try pkill as well (more aggressive)
        let pkill_cmd = format!("pkill -9 -P {} 2>/dev/null || true", pid);
        let _ = Command::new("sh").arg("-c").arg(&pkill_cmd).output();

        // Wait a moment
        std::thread::sleep(std::time::Duration::from_millis(200));

        // Check if still running - if so, it's likely in uninterruptible sleep
        let check = Command::new("ps")
            .arg("-p")
            .arg(pid.to_string())
            .arg("-o")
            .arg("state=")
            .output();

        if let Ok(check_output) = check {
            if check_output.status.success() {
                let state = String::from_utf8_lossy(&check_output.stdout)
                    .trim()
                    .to_string();
                if state == "D" || state == "UE" {
                    warn!(target: "kepler", pid = pid, state = %state, "Process is in uninterruptible sleep and cannot be killed");
                }
            }
        }

        Ok(())
    }

    #[cfg(windows)]
    {
        use std::process::Command;

        // Force kill immediately
        let output = Command::new("taskkill")
            .args(&["/PID", &pid.to_string(), "/F", "/T"])
            .output()
            .context(format!("Failed to force kill process {}", pid))?;

        if !output.status.success() {
            anyhow::bail!("Failed to force kill process {}", pid);
        }

        Ok(())
    }
}

/// Find project root directory
pub fn find_project_root() -> Result<PathBuf> {
    let mut current = std::env::current_dir()?;

    loop {
        // Look for project root indicators
        if current.join("src-tauri").exists()
            && current.join("src-tauri").join("Cargo.toml").exists()
        {
            return Ok(current);
        }

        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }

    anyhow::bail!("Could not find project root. Make sure you're in the kepler project directory.");
}

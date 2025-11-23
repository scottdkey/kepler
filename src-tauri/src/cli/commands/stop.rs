// Stop command handler - kills running kepler processes
use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;
use tracing::{info, warn};

/// Find and kill all running kepler processes (except the current one)
pub async fn handle_stop() -> Result<()> {
    let current_pid = std::process::id();
    info!(target: "kepler", "Stopping all kepler processes");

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

    // Kill processes gracefully
    let mut killed = 0;
    let mut failed = 0;

    for (pid, _) in &processes {
        if kill_process(*pid).is_ok() {
            killed += 1;
            info!(target: "kepler", pid = pid, "Killed process");
        } else {
            failed += 1;
            warn!(target: "kepler", pid = pid, "Failed to kill process");
        }
    }

    // Clean up PID files
    if let Ok(project_root) = find_project_root() {
        let pid_file = project_root.join(".kepler-watch.pid");
        if pid_file.exists() {
            if let Err(e) = fs::remove_file(&pid_file) {
                warn!(target: "kepler", error = %e, "Could not remove PID file");
            } else {
                info!(target: "kepler", "Cleaned up PID file");
            }
        }
    }

    if killed > 0 {
        info!(target: "kepler", count = killed, "Stopped processes");
    }
    if failed > 0 {
        warn!(target: "kepler", count = failed, "Processes could not be stopped");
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

/// Kill a process gracefully (SIGTERM, then SIGKILL if needed)
/// Uses non-blocking operations with timeouts to prevent hanging
fn kill_process(pid: u32) -> Result<()> {
    #[cfg(unix)]
    {
        use std::process::Command;
        use std::time::{Duration, Instant};

        // Try SIGTERM first (graceful shutdown) with timeout
        let term_cmd = format!("timeout 1 kill -TERM {} 2>/dev/null || true", pid);
        let _ = Command::new("sh").arg("-c").arg(&term_cmd).output();

        // Wait briefly for graceful shutdown (non-blocking check)
        let wait_start = Instant::now();
        while wait_start.elapsed() < Duration::from_secs(2) {
            // Quick check if process still exists
            let check = Command::new("ps")
                .arg("-p")
                .arg(pid.to_string())
                .arg("-o")
                .arg("pid=")
                .output();

            if let Ok(check_output) = check {
                if !check_output.status.success() || check_output.stdout.is_empty() {
                    // Process is gone
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }

        // Process still running after timeout, force kill immediately
        let kill_cmd = format!(
            "timeout 2 kill -KILL {} 2>/dev/null || kill -KILL {}",
            pid, pid
        );
        let _ = Command::new("sh").arg("-c").arg(&kill_cmd).output();

        Ok(())
    }

    #[cfg(windows)]
    {
        use std::process::Command;

        // Try graceful termination first
        let term_result = Command::new("taskkill")
            .args(&["/PID", &pid.to_string(), "/T"])
            .output();

        if term_result.is_ok() {
            // Wait a bit
            std::thread::sleep(std::time::Duration::from_secs(2));

            // Check if still running and force kill if needed
            let check = Command::new("tasklist")
                .args(&["/FI", &format!("PID eq {}", pid)])
                .output();

            if let Ok(check_output) = check {
                let stdout = String::from_utf8_lossy(&check_output.stdout);
                if stdout.contains(&pid.to_string()) {
                    // Still running, force kill
                    Command::new("taskkill")
                        .args(&["/PID", &pid.to_string(), "/F", "/T"])
                        .output()
                        .context(format!("Failed to kill process {}", pid))?;
                }
            }
        } else {
            // Force kill
            Command::new("taskkill")
                .args(&["/PID", &pid.to_string(), "/F", "/T"])
                .output()
                .context(format!("Failed to kill process {}", pid))?;
        }

        Ok(())
    }
}

/// Find project root directory
fn find_project_root() -> Result<PathBuf> {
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

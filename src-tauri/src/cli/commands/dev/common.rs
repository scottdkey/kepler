// Common utilities for dev command
use anyhow::{Context, Result};
use std::process::Command;
use std::time::Duration;
use tokio::time;
use tracing::info;

/// Find project root directory
pub fn find_project_root() -> Result<std::path::PathBuf> {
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

/// Get PID file path for a specific dev target
fn get_pid_file_path(
    project_root: &std::path::Path,
    target: &crate::args::DevTarget,
) -> std::path::PathBuf {
    let filename = match target {
        crate::args::DevTarget::Tauri => ".kepler-dev-tauri.pid",
        crate::args::DevTarget::Ios => ".kepler-dev-ios.pid",
        crate::args::DevTarget::Android => ".kepler-dev-android.pid",
        crate::args::DevTarget::Mac => ".kepler-dev-mac.pid",
        crate::args::DevTarget::Windows => ".kepler-dev-windows.pid",
        crate::args::DevTarget::Linux { .. } => ".kepler-dev-linux.pid",
        crate::args::DevTarget::Agent { .. } => ".kepler-dev-agent.pid",
        crate::args::DevTarget::Cloud => ".kepler-dev-cloud.pid",
    };
    project_root.join(filename)
}

/// Get target-specific process identifier from command line
/// This must be precise to avoid killing wrong processes
fn get_target_from_process_line(line: &str) -> Option<&str> {
    // Look for exact patterns: "kepler dev <target>" or "kepler dev --target <target>"
    // We need to be careful not to match partial strings (e.g., "mac" in "macOS")

    // Check for "kepler dev ios" or "kepler dev --target ios" (exact match)
    if line.contains("kepler") && (line.contains(" dev ios") || line.contains(" dev --target ios"))
    {
        // Make sure it's not "dev ios" as part of another word
        if !line.contains(" dev iosx")
            && !line.contains(" dev ios ")
            && !line.contains(" dev ios\n")
        {
            return Some("ios");
        }
    }

    // Check for "kepler dev mac" (must be exact, not "macOS" or "macOSX")
    if line.contains("kepler")
        && (line.contains(" dev mac ")
            || line.contains(" dev --target mac ")
            || line.ends_with(" dev mac")
            || line.ends_with(" dev --target mac"))
    {
        // Make sure it's not part of "macOS" or "macOSX"
        if !line.contains("macOS") && !line.contains("macOSX") {
            return Some("mac");
        }
    }

    if line.contains("kepler")
        && (line.contains(" dev android") || line.contains(" dev --target android"))
    {
        Some("android")
    } else if line.contains("kepler")
        && (line.contains(" dev windows") || line.contains(" dev --target windows"))
    {
        Some("windows")
    } else if line.contains("kepler")
        && (line.contains(" dev linux") || line.contains(" dev --target linux"))
    {
        Some("linux")
    } else if line.contains("kepler")
        && (line.contains(" dev agent") || line.contains(" dev --target agent"))
    {
        Some("agent")
    } else if line.contains("kepler")
        && (line.contains(" dev cloud") || line.contains(" dev --target cloud"))
    {
        Some("cloud")
    } else if line.contains("kepler")
        && (line.contains(" dev tauri") || line.contains(" dev --target tauri"))
    {
        Some("tauri")
    } else {
        None
    }
}

/// Kill existing kepler dev processes for a SPECIFIC TARGET only
/// This allows multiple dev processes to run simultaneously for different targets
pub async fn kill_existing_dev_processes_for_target(target: &crate::args::DevTarget) -> Result<()> {
    let current_pid = std::process::id();

    // Determine target identifier string
    let target_str = match target {
        crate::args::DevTarget::Tauri => "tauri",
        crate::args::DevTarget::Ios => "ios",
        crate::args::DevTarget::Android => "android",
        crate::args::DevTarget::Mac => "mac",
        crate::args::DevTarget::Windows => "windows",
        crate::args::DevTarget::Linux { .. } => "linux",
        crate::args::DevTarget::Agent { .. } => "agent",
        crate::args::DevTarget::Cloud => "cloud",
    };

    // First, try to kill processes from target-specific PID file
    // But first verify the process is actually still running and for the same target
    if let Ok(project_root) = find_project_root() {
        let pid_file = get_pid_file_path(&project_root, target);
        if pid_file.exists() {
            if let Ok(pid_str) = std::fs::read_to_string(&pid_file) {
                if let Ok(pid) = pid_str.trim().parse::<u32>() {
                    if pid != current_pid {
                        // Verify the process is still running and is actually for this target
                        if is_process_running_and_for_target(pid, target_str).await {
                            info!(target: "dev", pid = pid, target = target_str, "Found existing dev process for target from PID file, killing it");
                            kill_process_by_pid(pid).await?;
                        }
                        // Remove PID file regardless (it might be stale)
                        let _ = std::fs::remove_file(&pid_file);
                    }
                }
            }
        }
    }

    // Also check for running kepler dev processes for THIS SPECIFIC TARGET
    #[cfg(unix)]
    {
        let output = Command::new("ps")
            .args(&["-eo", "pid,args"])
            .output()
            .context("Failed to run ps command")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            // Only kill processes for the same target
            if let Some(process_target) = get_target_from_process_line(line) {
                if process_target == target_str {
                    let parts: Vec<&str> = line.trim().split_whitespace().collect();
                    if let Some(pid_str) = parts.get(0) {
                        if let Ok(pid) = pid_str.parse::<u32>() {
                            if pid != current_pid {
                                info!(target: "dev", pid = pid, target = target_str, "Found existing kepler dev process for target, killing it");
                                kill_process_by_pid(pid).await?;
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(windows)]
    {
        let output = Command::new("tasklist")
            .args(&["/FO", "CSV", "/NH", "/V"])
            .output()
            .context("Failed to run tasklist command")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if let Some(process_target) = get_target_from_process_line(line) {
                if process_target == target_str {
                    let parts: Vec<&str> = line.split(',').collect();
                    if let Some(pid_str) = parts.get(1) {
                        let pid_str = pid_str.trim_matches('"');
                        if let Ok(pid) = pid_str.parse::<u32>() {
                            if pid != current_pid {
                                info!(target: "dev", pid = pid, target = target_str, "Found existing kepler dev process for target, killing it");
                                kill_process_by_pid(pid).await?;
                            }
                        }
                    }
                }
            }
        }
    }

    // Only kill npm/tauri dev processes that are related to THIS TARGET
    // We can't easily determine which npm process belongs to which target,
    // so we'll be more conservative and only kill if we're sure it's for this target
    // This is a best-effort cleanup - the PID file approach above is more reliable

    // Wait a moment for processes to die
    time::sleep(Duration::from_millis(500)).await;

    Ok(())
}

/// Check if a process is still running and matches the target
async fn is_process_running_and_for_target(pid: u32, target_str: &str) -> bool {
    #[cfg(unix)]
    {
        if let Ok(output) = Command::new("ps")
            .args(&["-p", &pid.to_string(), "-o", "args="])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if let Some(process_target) = get_target_from_process_line(&stdout) {
                    return process_target == target_str;
                }
            }
        }
    }

    #[cfg(windows)]
    {
        if let Ok(output) = Command::new("tasklist")
            .args(&["/FO", "CSV", "/NH", "/FI", &format!("PID eq {}", pid), "/V"])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if let Some(process_target) = get_target_from_process_line(&stdout) {
                    return process_target == target_str;
                }
            }
        }
    }

    false
}

/// Kill a process by PID (only the specific process, not the process group)
/// This is safer and won't kill child processes that might be needed
pub async fn kill_process_by_pid(pid: u32) -> Result<()> {
    #[cfg(unix)]
    {
        // Try SIGTERM first to just the process (not the group)
        let _ = Command::new("kill")
            .arg("-TERM")
            .arg(pid.to_string()) // Positive PID kills only this process
            .output();

        // Wait a bit
        time::sleep(Duration::from_millis(500)).await;

        // Check if still running
        let check = Command::new("ps").arg("-p").arg(pid.to_string()).output();

        if let Ok(check_output) = check {
            if check_output.status.success() && !check_output.stdout.is_empty() {
                // Still running, force kill just this process
                let _ = Command::new("kill")
                    .arg("-KILL")
                    .arg(pid.to_string()) // Positive PID kills only this process
                    .output();
            }
        }
    }

    #[cfg(windows)]
    {
        // Try graceful termination
        let _ = Command::new("taskkill")
            .args(&["/PID", &pid.to_string(), "/T"])
            .output();

        // Wait a bit
        time::sleep(Duration::from_millis(500)).await;

        // Force kill if still running
        let _ = Command::new("taskkill")
            .args(&["/PID", &pid.to_string(), "/F", "/T"])
            .output();
    }

    Ok(())
}

/// Kill all processes using a specific port
pub async fn kill_port_processes(port: u16) {
    #[cfg(unix)]
    {
        // Kill processes using the specified port - try multiple times
        for _ in 0..3 {
            if let Ok(output) = Command::new("lsof")
                .args(&["-ti", &format!(":{}", port)])
                .output()
            {
                if !output.stdout.is_empty() {
                    let stdout_str = String::from_utf8_lossy(&output.stdout).to_string();
                    let pids: Vec<&str> = stdout_str.trim().split('\n').collect();
                    for pid in pids {
                        if !pid.is_empty() {
                            // Kill the process and its children
                            let _ = Command::new("kill").arg("-9").arg(pid).output();
                            // Also try to kill the process group
                            let _ = Command::new("kill")
                                .arg("-9")
                                .arg(format!("-{}", pid))
                                .output();
                        }
                    }
                    time::sleep(Duration::from_millis(200)).await;
                } else {
                    break; // Port is free
                }
            }
        }

        // Don't kill npm/vite processes globally - they might be for other dev targets
        // Only kill processes that are actually using this specific port
        // The lsof-based killing above should be sufficient
    }

    #[cfg(windows)]
    {
        // On Windows, use netstat to find processes using the port
        if let Ok(output) = Command::new("netstat").args(&["-ano"]).output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if line.contains(&format!(":{}", port)) {
                    // Extract PID from netstat output
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if let Some(pid_str) = parts.last() {
                        if let Ok(pid) = pid_str.parse::<u32>() {
                            let _ = Command::new("taskkill")
                                .args(&["/F", "/PID", &pid.to_string()])
                                .output();
                        }
                    }
                }
            }
        }
    }
}

/// Check if an event should trigger a rebuild
pub fn should_rebuild(event: &notify::Event) -> bool {
    // Only rebuild on file modifications, not on metadata changes
    matches!(
        event.kind,
        notify::EventKind::Modify(_) | notify::EventKind::Create(_) | notify::EventKind::Remove(_)
    ) && event.paths.iter().any(|p| {
        // Ignore changes in target directory (build artifacts)
        let path_str = p.to_string_lossy();
        if path_str.contains("/target/") || path_str.contains("\\target\\") {
            return false;
        }
        // Ignore changes to .app bundles (we create these)
        if path_str.ends_with(".app") || path_str.contains(".app/") {
            return false;
        }
        // Only watch Rust source files
        p.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext == "rs")
            .unwrap_or(false)
    })
}

/// Rebuild on file change
pub async fn rebuild_on_change(cli_only: bool) -> Result<()> {
    use crate::utils::install::{build_and_install_with_profile, build_kepler_with_profile};
    use std::time::Instant;

    info!(target: "dev", "File change detected, rebuilding");
    let start = Instant::now();

    // Use dev profile for faster rebuilds during development
    if cli_only {
        build_kepler_with_profile(true).await?;
        let elapsed = start.elapsed().as_secs_f64();
        info!(target: "dev", duration_secs = elapsed, "Rebuild complete");
    } else {
        build_and_install_with_profile(true).await?;
        let elapsed = start.elapsed().as_secs_f64();
        info!(target: "dev", duration_secs = elapsed, "Rebuild and install complete");
    }

    Ok(())
}

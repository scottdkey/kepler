// Common utility for running killable processes with timeout and signal handling
// This ensures all processes can be interrupted with Ctrl+C and won't hang indefinitely
use anyhow::{Context, Result};
use std::process::Command as StdCommand;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::{Child, Command};
use tokio::signal;
use tokio::time::timeout;
use tracing::warn;

/// Wait for a process to complete with timeout and signal handling
/// This ensures processes can be killed with Ctrl+C and won't hang indefinitely
///
/// # Arguments
/// * `child` - The spawned child process
/// * `process_name` - Name of the process for logging
/// * `timeout_duration` - Maximum time to wait before killing the process
///
/// # Returns
/// * `Ok(ExitStatus)` - Process completed successfully
/// * `Err` - Process was killed, timed out, or failed
pub async fn wait_for_process_with_timeout(
    mut child: Child,
    process_name: &str,
    timeout_duration: Duration,
) -> Result<std::process::ExitStatus> {
    let child_pid = child.id();

    // Set up signal handlers for graceful shutdown
    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_clone = shutdown.clone();
    let process_name_static = process_name.to_string(); // Clone for 'static lifetime

    #[cfg(unix)]
    {
        let shutdown_signal = shutdown.clone();
        let process_name_unix = process_name_static.clone();
        tokio::spawn(async move {
            let mut sigterm = match signal::unix::signal(signal::unix::SignalKind::terminate()) {
                Ok(s) => s,
                Err(_) => return,
            };
            let mut sigint = match signal::unix::signal(signal::unix::SignalKind::interrupt()) {
                Ok(s) => s,
                Err(_) => return,
            };

            loop {
                tokio::select! {
                    _ = sigterm.recv() => {
                        warn!(target: "process", process = process_name_unix.as_str(), "Received SIGTERM, shutting down");
                        shutdown_signal.store(true, Ordering::Relaxed);
                        break;
                    }
                    _ = sigint.recv() => {
                        warn!(target: "process", process = process_name_unix.as_str(), "Received SIGINT, shutting down");
                        shutdown_signal.store(true, Ordering::Relaxed);
                        break;
                    }
                }
            }
        });
    }

    #[cfg(windows)]
    {
        let shutdown_signal = shutdown.clone();
        let process_name_windows = process_name_static.clone();
        tokio::spawn(async move {
            if let Ok(mut ctrl_c) = signal::windows::ctrl_c() {
                let _ = ctrl_c.recv().await;
                warn!(target: "process", process = process_name_windows.as_str(), "Received Ctrl+C, shutting down");
                shutdown_signal.store(true, Ordering::Relaxed);
            }
        });
    }

    // Wait for process with timeout and signal handling
    tokio::select! {
        result = timeout(timeout_duration, child.wait()) => {
            match result {
                Ok(Ok(status)) => Ok(status),
                Ok(Err(e)) => anyhow::bail!("Failed to wait for {}: {}", process_name, e),
                Err(_) => {
                    // Timeout - kill the process
                    warn!(target: "process", process = process_name, timeout_secs = timeout_duration.as_secs(), "Process timed out, killing");
                    let _ = child.kill().await;

                    // Kill process group on Unix
                    #[cfg(unix)]
                    if let Some(pid) = child_pid {
                        let _ = StdCommand::new("kill")
                            .arg("-KILL")
                            .arg(format!("-{}", pid))
                            .output();
                    }

                    #[cfg(windows)]
                    if let Some(pid) = child_pid {
                        let _ = StdCommand::new("taskkill")
                            .args(&["/PID", &pid.to_string(), "/F", "/T"])
                            .output();
                    }

                    anyhow::bail!("{} timed out after {:?} and was killed", process_name, timeout_duration);
                }
            }
        }
        _ = async {
            while !shutdown_clone.load(Ordering::Relaxed) {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        } => {
            // Signal received - kill the process
            warn!(target: "process", process = process_name, "Signal received, killing process");
            let _ = child.kill().await;

            // Kill process group on Unix
            #[cfg(unix)]
            if let Some(pid) = child_pid {
                let _ = StdCommand::new("kill")
                    .arg("-KILL")
                    .arg(format!("-{}", pid))
                    .output();
            }

            #[cfg(windows)]
            if let Some(pid) = child_pid {
                let _ = StdCommand::new("taskkill")
                    .args(&["/PID", &pid.to_string(), "/F", "/T"])
                    .output();
            }

            anyhow::bail!("{} was interrupted by signal", process_name);
        }
    }
}

/// Spawn a command and wait for it with timeout and signal handling
/// This is a convenience function that combines Command::spawn() and wait_for_process_with_timeout()
///
/// # Arguments
/// * `cmd` - The command to spawn (must have pre_exec set if needed)
/// * `process_name` - Name of the process for logging
/// * `timeout_duration` - Maximum time to wait before killing the process
///
/// # Returns
/// * `Ok(ExitStatus)` - Process completed successfully
/// * `Err` - Process was killed, timed out, or failed
pub async fn spawn_and_wait_with_timeout(
    mut cmd: Command,
    process_name: &str,
    timeout_duration: Duration,
) -> Result<std::process::ExitStatus> {
    // CRITICAL: Stay in same process group - no exceptions
    // This ensures processes can receive signals (Ctrl+C) and be interrupted properly
    #[cfg(unix)]
    {
        unsafe {
            cmd.pre_exec(|| Ok(())); // Explicitly stay in same process group
        }
    }

    let child = cmd
        .spawn()
        .with_context(|| format!("Failed to spawn {}", process_name))?;
    wait_for_process_with_timeout(child, process_name, timeout_duration).await
}

/// Get a default timeout duration for a process type
pub fn get_default_timeout(process_type: &str) -> Duration {
    match process_type {
        "build" | "install" | "update" => Duration::from_secs(3600 * 2), // 2 hours for long operations
        "gen" => Duration::from_secs(3600), // 1 hour for code generation
        "docker" => Duration::from_secs(3600), // 1 hour for Docker builds
        _ => Duration::from_secs(1800),     // 30 minutes default
    }
}

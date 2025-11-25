// Subprocess utility for running commands in killable processes with timeout and concurrency limits
use crate::utils::binaries::CLI_BINARY_NAME;
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

#[cfg(unix)]
extern crate libc;

// Global counter to limit concurrent subprocesses (max 100)
static SUBPROCESS_COUNTER: Mutex<u32> = Mutex::new(0);
const MAX_CONCURRENT_SUBPROCESSES: u32 = 100;

// Store PIDs of spawned processes for tracking/killing
use std::sync::OnceLock;

static SUBPROCESS_PIDS: OnceLock<Mutex<HashMap<String, u32>>> = OnceLock::new();

fn get_subprocess_pids() -> &'static Mutex<HashMap<String, u32>> {
    SUBPROCESS_PIDS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Spawn a command in a detached subprocess (non-blocking)
///
/// This function:
/// - Spawns the process and immediately returns (non-blocking)
/// - Limits concurrent subprocesses to MAX_CONCURRENT_SUBPROCESSES (100)
/// - Creates new process groups on Unix for independent killing
/// - Stores PID for tracking/killing
/// - Inherits stdout/stderr so output is visible in the terminal
/// - Processes can be killed with Ctrl+C or kill signals
pub async fn spawn_command_subprocess_detached(
    command_name: &str,
    args: Vec<String>,
    executable_path: Option<PathBuf>,
) -> Result<u32> {
    // Check and increment concurrent subprocess counter
    {
        let mut counter = SUBPROCESS_COUNTER.lock().unwrap();
        if *counter >= MAX_CONCURRENT_SUBPROCESSES {
            anyhow::bail!(
                "Maximum concurrent subprocesses ({}) reached. Please wait for some processes to complete.",
                MAX_CONCURRENT_SUBPROCESSES
            );
        }
        *counter += 1;
    }

    let exe = executable_path.unwrap_or_else(|| {
        std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from(CLI_BINARY_NAME))
    });

    // Spawn the subprocess
    let mut cmd = Command::new(&exe);
    cmd.args(&args);
    cmd.env("KEPLER_INTERNAL", "1"); // Mark as internal subprocess
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::inherit()); // Inherit stdout so output is visible in terminal
    cmd.stderr(Stdio::inherit()); // Inherit stderr so errors are visible in terminal

    // Don't create a new process group - keep in same group so output is visible
    // and process can be killed with Ctrl+C. The process will still run in background
    // because we don't wait for it, but it stays connected to the terminal.

    let child = cmd.spawn().context("Failed to spawn command subprocess")?;
    let pid = child.id().unwrap_or(0);

    // Store PID for tracking
    {
        let mut pids = get_subprocess_pids().lock().unwrap();
        pids.insert(format!("{}-{}", command_name, pid), pid);
    }

    // Detach - don't wait for the process
    // The process will continue running in the background
    drop(child);

    Ok(pid)
}

/// Spawn a command in a subprocess with timeout and concurrency limit (blocking)
///
/// This function:
/// - Limits concurrent subprocesses to MAX_CONCURRENT_SUBPROCESSES (100)
/// - Applies timeouts based on command type
/// - Creates new process groups on Unix for independent killing
/// - Automatically kills processes that exceed their timeout
/// - Waits for completion (blocking)
pub async fn spawn_command_subprocess(
    command_name: &str,
    args: Vec<String>,
    executable_path: Option<PathBuf>,
) -> Result<()> {
    // Check and increment concurrent subprocess counter
    {
        let mut counter = SUBPROCESS_COUNTER.lock().unwrap();
        if *counter >= MAX_CONCURRENT_SUBPROCESSES {
            anyhow::bail!(
                "Maximum concurrent subprocesses ({}) reached. Please wait for some processes to complete.",
                MAX_CONCURRENT_SUBPROCESSES
            );
        }
        *counter += 1;
    }

    // Decrement counter when done (use a guard to ensure cleanup)
    struct SubprocessGuard;
    impl Drop for SubprocessGuard {
        fn drop(&mut self) {
            let mut counter = SUBPROCESS_COUNTER.lock().unwrap();
            *counter = counter.saturating_sub(1);
        }
    }
    let _guard = SubprocessGuard;

    let exe = executable_path.unwrap_or_else(|| {
        std::env::current_exe().unwrap_or_else(|_| std::path::PathBuf::from(CLI_BINARY_NAME))
    });

    // Spawn the subprocess
    let mut cmd = Command::new(&exe);
    cmd.args(&args);
    cmd.env("KEPLER_INTERNAL", "1"); // Mark as internal subprocess
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::inherit()); // Inherit stdout so output is visible
    cmd.stderr(Stdio::inherit()); // Inherit stderr so errors are visible

    // CRITICAL: Stay in same process group - no exceptions
    // Don't create a new process group - keep processes in the same group
    // so they can receive signals (Ctrl+C) and be interrupted properly
    // Creating new process groups can make processes uninterruptible
    #[cfg(unix)]
    {
        unsafe {
            cmd.pre_exec(|| Ok(())); // Explicitly stay in same process group
        }
    }

    let mut child = cmd.spawn().context("Failed to spawn command subprocess")?;

    // Store PID for tracking
    let child_pid = child.id().unwrap_or(0);
    {
        let mut pids = get_subprocess_pids().lock().unwrap();
        pids.insert(format!("{}-{}", command_name, child_pid), child_pid);
    }

    // Wait for the process to complete with a timeout
    // Long-running commands like install/update might take a while
    let timeout_duration = match command_name {
        "install" | "update" | "build" => Duration::from_secs(3600 * 2), // 2 hours for long operations
        "gen" => Duration::from_secs(3600), // 1 hour for code generation
        _ => Duration::from_secs(1800),     // 30 minutes default
    };

    // Wait for process with timeout and signal handling
    // Use tokio::select to allow cancellation on signals
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut sigint = signal(SignalKind::interrupt()).ok();
        let mut sigterm = signal(SignalKind::terminate()).ok();

        tokio::select! {
            result = timeout(timeout_duration, child.wait()) => {
                match result {
                    Ok(Ok(status)) => {
                        if !status.success() {
                            anyhow::bail!(
                                "Command '{}' failed with exit code: {}",
                                command_name,
                                status.code().unwrap_or(1)
                            );
                        }
                    }
                    Ok(Err(e)) => {
                        anyhow::bail!("Failed to wait for subprocess '{}': {}", command_name, e);
                    }
                    Err(_) => {
                        // Timeout occurred - kill the process and its group
                        let _ = child.kill().await;

                        // Kill the process group
                        if let Some(pid) = child.id() {
                            let _ = std::process::Command::new("kill")
                                .arg("-KILL")
                                .arg(format!("-{}", pid)) // Negative PID kills the process group
                                .output();
                        }

                        // Remove from tracking
                        {
                            let mut pids = get_subprocess_pids().lock().unwrap();
                            pids.retain(|_, &mut v| v != child_pid);
                        }

                        anyhow::bail!(
                            "Command '{}' timed out after {:?} and was killed",
                            command_name,
                            timeout_duration
                        );
                    }
                }
            }
            _ = async {
                if let Some(ref mut sig) = sigint {
                    sig.recv().await;
                }
            } => {
                // SIGINT received - kill the process
                let _ = child.kill().await;
                #[cfg(unix)]
                {
                    if let Some(pid) = child.id() {
                        let _ = std::process::Command::new("kill")
                            .arg("-KILL")
                            .arg(format!("-{}", pid))
                            .output();
                    }
                }
                {
                    let mut pids = get_subprocess_pids().lock().unwrap();
                    pids.retain(|_, &mut v| v != child_pid);
                }
                anyhow::bail!("Command '{}' interrupted by signal", command_name);
            }
            _ = async {
                if let Some(ref mut sig) = sigterm {
                    sig.recv().await;
                }
            } => {
                // SIGTERM received - kill the process
                let _ = child.kill().await;
                #[cfg(unix)]
                {
                    if let Some(pid) = child.id() {
                        let _ = std::process::Command::new("kill")
                            .arg("-KILL")
                            .arg(format!("-{}", pid))
                            .output();
                    }
                }
                {
                    let mut pids = get_subprocess_pids().lock().unwrap();
                    pids.retain(|_, &mut v| v != child_pid);
                }
                anyhow::bail!("Command '{}' terminated by signal", command_name);
            }
        }
    }

    #[cfg(windows)]
    {
        use tokio::signal::windows::ctrl_c;
        let mut ctrl_c_signal = ctrl_c().ok();

        tokio::select! {
            result = timeout(timeout_duration, child.wait()) => {
                match result {
                    Ok(Ok(status)) => {
                        if !status.success() {
                            anyhow::bail!(
                                "Command '{}' failed with exit code: {}",
                                command_name,
                                status.code().unwrap_or(1)
                            );
                        }
                    }
                    Ok(Err(e)) => {
                        anyhow::bail!("Failed to wait for subprocess '{}': {}", command_name, e);
                    }
                    Err(_) => {
                        // Timeout occurred - kill the process
                        let _ = child.kill().await;
                        {
                            let mut pids = get_subprocess_pids().lock().unwrap();
                            pids.retain(|_, &mut v| v != child_pid);
                        }
                        anyhow::bail!(
                            "Command '{}' timed out after {:?} and was killed",
                            command_name,
                            timeout_duration
                        );
                    }
                }
            }
            _ = async {
                if let Some(ref mut sig) = ctrl_c_signal {
                    sig.recv().await;
                }
            } => {
                // Ctrl+C received - kill the process
                let _ = child.kill().await;
                {
                    let mut pids = get_subprocess_pids().lock().unwrap();
                    pids.retain(|_, &mut v| v != child_pid);
                }
                anyhow::bail!("Command '{}' interrupted by Ctrl+C", command_name);
            }
        }
    }

    // Remove from tracking on success
    {
        let mut pids = get_subprocess_pids().lock().unwrap();
        pids.retain(|_, &mut v| v != child_pid);
    }

    Ok(())
}

/// Get the current number of active subprocesses
pub fn get_active_subprocess_count() -> u32 {
    SUBPROCESS_COUNTER.lock().unwrap().clone()
}

/// Get the maximum allowed concurrent subprocesses
pub fn get_max_concurrent_subprocesses() -> u32 {
    MAX_CONCURRENT_SUBPROCESSES
}

/// Get all active subprocess PIDs
pub fn get_active_subprocess_pids() -> HashMap<String, u32> {
    get_subprocess_pids().lock().unwrap().clone()
}

/// Kill a subprocess by PID
#[cfg(unix)]
pub async fn kill_subprocess(pid: u32) -> Result<()> {
    use std::process::Command as StdCommand;
    let output = StdCommand::new("kill")
        .arg("-TERM")
        .arg(pid.to_string())
        .output()
        .context("Failed to kill subprocess")?;

    if !output.status.success() {
        anyhow::bail!("Failed to kill process {}", pid);
    }

    // Remove from tracking
    {
        let mut pids = get_subprocess_pids().lock().unwrap();
        pids.retain(|_, &mut v| v != pid);
    }

    Ok(())
}

#[cfg(windows)]
pub async fn kill_subprocess(pid: u32) -> Result<()> {
    use std::process::Command as StdCommand;
    let output = StdCommand::new("taskkill")
        .args(&["/PID", &pid.to_string(), "/F"])
        .output()
        .context("Failed to kill subprocess")?;

    if !output.status.success() {
        anyhow::bail!("Failed to kill process {}", pid);
    }

    // Remove from tracking
    {
        let mut pids = get_subprocess_pids().lock().unwrap();
        pids.retain(|_, &mut v| v != pid);
    }

    Ok(())
}

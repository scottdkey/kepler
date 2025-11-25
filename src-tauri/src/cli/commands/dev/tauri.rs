// Tauri dev server handler
use super::common::{find_project_root, rebuild_on_change, should_rebuild};
use crate::utils::wait_for_process_with_timeout;
// Port handling is done in the calling function
use anyhow::{Context, Result};
use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::signal;
use tracing::{info, warn};

/// Internal dev handler - this is what runs for Tauri dev
pub async fn handle_dev_internal(cli_only: bool, port: u16) -> Result<()> {
    use crate::utils::install::{build_and_install_with_profile, build_kepler_with_profile};

    // Set up signal handlers for graceful shutdown
    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_clone = shutdown.clone();

    // Handle SIGTERM and SIGINT - continuously listen for signals
    #[cfg(unix)]
    {
        let shutdown_signal = shutdown.clone();
        tokio::spawn(async move {
            let mut sigterm = match signal::unix::signal(signal::unix::SignalKind::terminate()) {
                Ok(s) => s,
                Err(_) => return,
            };
            let mut sigint = match signal::unix::signal(signal::unix::SignalKind::interrupt()) {
                Ok(s) => s,
                Err(_) => return,
            };

            // Continuously listen for signals until shutdown
            loop {
                tokio::select! {
                    _ = sigterm.recv() => {
                        warn!(target: "tauri", "Received SIGTERM, shutting down gracefully");
                        shutdown_signal.store(true, Ordering::Relaxed);
                        break;
                    }
                    _ = sigint.recv() => {
                        warn!(target: "tauri", "Received SIGINT, shutting down gracefully");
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
        tokio::spawn(async move {
            if let Ok(mut ctrl_c) = signal::windows::ctrl_c() {
                let _ = ctrl_c.recv().await;
                warn!(target: "tauri", "Received Ctrl+C, shutting down gracefully");
                shutdown_signal.store(true, Ordering::Relaxed);
            }
        });
    }

    info!(target: "tauri", "Development mode active");
    info!(target: "tauri", "Watching for file changes in src-tauri/src/");
    if cli_only {
        info!(target: "tauri", "Will automatically rebuild CLI on changes");
    } else {
        info!(target: "tauri", "Will automatically rebuild and install on changes");
    }

    // Find project root
    let project_root = find_project_root()?;
    let src_dir = project_root.join("src-tauri").join("src");

    // Start Tauri dev server (which will also start Vite) in background
    // Use utility function to ensure it's killable
    if !cli_only {
        info!(target: "tauri", port = port, "Starting Tauri dev server (includes Vite dev server)");

        // Set port environment variables
        std::env::set_var("VITE_PORT", port.to_string());
        std::env::set_var("TAURI_DEV_PORT", port.to_string());

        // Determine npm command (npm or npm.cmd on Windows)
        let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };

        let mut tauri_cmd = Command::new(npm_cmd);
        tauri_cmd.args(&["run", "tauri:dev"]);
        tauri_cmd.current_dir(&project_root);
        tauri_cmd.env("VITE_PORT", port.to_string());
        tauri_cmd.env("TAURI_DEV_PORT", port.to_string());
        tauri_cmd.stdin(Stdio::null());
        tauri_cmd.stdout(Stdio::inherit());
        tauri_cmd.stderr(Stdio::inherit());

        // Spawn Tauri dev server in background using utility function
        // Use very long timeout (24 hours) since dev servers run indefinitely
        // The utility will still respond to signals immediately
        let timeout = Duration::from_secs(86400); // 24 hours

        // CRITICAL: Stay in same process group so signals work
        #[cfg(unix)]
        {
            unsafe {
                tauri_cmd.pre_exec(|| Ok(()));
            }
        }

        match tauri_cmd.spawn() {
            Ok(child) => {
                let pid = child.id().unwrap_or(0);
                info!(target: "tauri", pid = pid, "Tauri dev server started");

                // Run in background task - utility will handle signals and killing
                tokio::spawn(async move {
                    if let Err(e) =
                        wait_for_process_with_timeout(child, "Tauri dev server", timeout).await
                    {
                        // Process was interrupted or killed - this is expected on Ctrl+C
                        if e.to_string().contains("interrupted") || e.to_string().contains("signal")
                        {
                            info!(target: "tauri", "Tauri dev server stopped by signal");
                        } else {
                            warn!(target: "tauri", error = %e, "Tauri dev server error");
                        }
                    }
                });
            }
            Err(e) => {
                warn!(target: "tauri", error = %e, "Failed to start Tauri dev server");
                warn!(target: "tauri", "Make sure npm is installed and 'npm install' has been run");
            }
        }
    }

    if !src_dir.exists() {
        anyhow::bail!("Source directory not found: {:?}", src_dir);
    }

    // Create a channel to receive file system events
    let (tx, rx) = mpsc::channel();

    // Create a watcher
    let mut watcher =
        RecommendedWatcher::new(tx, Config::default()).context("Failed to create file watcher")?;

    // Watch the src directory recursively
    watcher
        .watch(&src_dir, RecursiveMode::Recursive)
        .context("Failed to start watching directory")?;

    info!(target: "tauri", path = %src_dir.display(), "Watching directory");
    info!(target: "tauri", pid = std::process::id(), "Process ID");
    info!(target: "tauri", "Press Ctrl+C to stop gracefully");

    // Debounce timer - wait for events to settle before rebuilding
    let mut last_event_time = Instant::now();
    let debounce_duration = Duration::from_millis(500);
    let mut rebuild_pending = false;

    // Build once initially (use dev profile for faster builds)
    info!(target: "tauri", "Building initial version (dev profile for speed)");
    if cli_only {
        build_kepler_with_profile(true).await?;
    } else {
        build_and_install_with_profile(true).await?;
    }

    // Event loop with signal checking
    loop {
        // Check for shutdown signal first
        if shutdown_clone.load(Ordering::Relaxed) {
            info!(target: "tauri", "Shutting down dev process");
            // Tauri dev server will be killed by the utility function when signal is received
            break;
        }

        // Use tokio::select to check both signals and file events
        tokio::select! {
            // Check for shutdown signal
            _ = async {
                while !shutdown_clone.load(Ordering::Relaxed) {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            } => {
                info!(target: "tauri", "Shutting down dev process");
                break;
            }
            // Check for file events
            event_result = async {
                match rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(result) => Some(result),
                    Err(mpsc::RecvTimeoutError::Timeout) => None,
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        warn!(target: "tauri", "File watcher disconnected");
                        // Return an error wrapped in Some to signal disconnection
                        Some(Err(notify::Error::generic("File watcher disconnected")))
                    }
                }
            } => {
                match event_result {
                    Some(Ok(event)) => {
                        // Only rebuild on actual file modifications
                        if should_rebuild(&event) {
                            last_event_time = Instant::now();
                            rebuild_pending = true;
                        }
                    }
                    Some(Err(e)) => {
                        warn!(target: "tauri", error = %e, "Watch error");
                        break;
                    }
                    None => {
                        // Timeout - check if we should rebuild (debounce)
                        if rebuild_pending && last_event_time.elapsed() >= debounce_duration {
                            rebuild_pending = false;
                            if let Err(e) = rebuild_on_change(cli_only).await {
                                warn!(target: "tauri", error = %e, "Rebuild error");
                                // Don't break on rebuild errors, just log them
                            }
                        }
                    }
                }
            }
        }
    }

    // Cleanup PID file on exit (target-specific)
    if let Ok(project_root) = find_project_root() {
        // Try to remove all possible PID files (in case we don't know which one was used)
        let pid_files = [
            ".kepler-dev-tauri.pid",
            ".kepler-dev-ios.pid",
            ".kepler-dev-android.pid",
            ".kepler-dev-mac.pid",
            ".kepler-dev-windows.pid",
            ".kepler-dev-linux.pid",
            ".kepler-dev-agent.pid",
            ".kepler-dev-cloud.pid",
            ".kepler-dev-cli.pid",
        ];
        for filename in &pid_files {
            let pid_file = project_root.join(filename);
            let _ = std::fs::remove_file(&pid_file);
        }
    }

    // Tauri dev server is killed by the utility function when signal is received

    info!(target: "tauri", "Dev process stopped");
    Ok(())
}

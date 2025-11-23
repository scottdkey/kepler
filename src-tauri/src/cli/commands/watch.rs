// Dev command handler - watches for file changes and rebuilds/installs
use anyhow::{Context, Result};
use std::process::Stdio;
use std::sync::Mutex;
use tokio::process::Command;
use tracing::{info, warn};

#[cfg(unix)]
extern crate libc;

// Global handle for dev process (iOS/Android/Mac) so we can wait for it
static DEV_PROCESS_HANDLE: Mutex<Option<tokio::process::Child>> = Mutex::new(None);

/// Kill existing kepler dev processes
async fn kill_existing_dev_processes() -> Result<()> {
    use std::process::Command;

    let current_pid = std::process::id();

    // First, try to kill processes from PID file
    if let Ok(project_root) = find_project_root() {
        let pid_file = project_root.join(".kepler-watch.pid");
        if pid_file.exists() {
            if let Ok(pid_str) = std::fs::read_to_string(&pid_file) {
                if let Ok(pid) = pid_str.trim().parse::<u32>() {
                    if pid != current_pid {
                        info!(target: "kepler", pid = pid, "Found existing dev process from PID file, killing it");
                        kill_process_by_pid(pid).await?;
                        // Remove PID file
                        let _ = std::fs::remove_file(&pid_file);
                    }
                }
            }
        }
    }

    // Also check for running kepler dev processes
    #[cfg(unix)]
    {
        let output = Command::new("ps")
            .args(&["-eo", "pid,args"])
            .output()
            .context("Failed to run ps command")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            // Look for kepler dev processes (but not the current one)
            if line.contains("kepler")
                && (line.contains(" dev") || line.contains("KEPLER_DEV_WATCH"))
            {
                let parts: Vec<&str> = line.trim().split_whitespace().collect();
                if let Some(pid_str) = parts.get(0) {
                    if let Ok(pid) = pid_str.parse::<u32>() {
                        if pid != current_pid {
                            info!(target: "kepler", pid = pid, "Found existing kepler dev process, killing it");
                            kill_process_by_pid(pid).await?;
                        }
                    }
                }
            }
        }
    }

    #[cfg(windows)]
    {
        let output = Command::new("tasklist")
            .args(&["/FO", "CSV", "/NH"])
            .output()
            .context("Failed to run tasklist command")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.contains("kepler")
                && (line.contains(" dev") || line.contains("KEPLER_DEV_WATCH"))
            {
                let parts: Vec<&str> = line.split(',').collect();
                if let Some(pid_str) = parts.get(1) {
                    let pid_str = pid_str.trim_matches('"');
                    if let Ok(pid) = pid_str.parse::<u32>() {
                        if pid != current_pid {
                            info!(target: "kepler", pid = pid, "Found existing kepler dev process, killing it");
                            kill_process_by_pid(pid).await?;
                        }
                    }
                }
            }
        }
    }

    // Also kill any npm/tauri dev processes that might be running
    #[cfg(unix)]
    {
        let _ = Command::new("pkill")
            .args(&["-f", "npm.*tauri:dev"])
            .output();
        let _ = Command::new("pkill").args(&["-f", "tauri dev"]).output();
    }

    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(&["/F", "/IM", "node.exe", "/FI", "WINDOWTITLE eq *tauri*"])
            .output();
    }

    // Wait a moment for processes to die
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    Ok(())
}

/// Kill a process by PID (and its process group on Unix)
async fn kill_process_by_pid(pid: u32) -> Result<()> {
    use std::process::Command;

    #[cfg(unix)]
    {
        // Try SIGTERM first to the process group (negative PID kills the group)
        let _ = Command::new("kill")
            .arg("-TERM")
            .arg(format!("-{}", pid)) // Negative PID kills the process group
            .output();

        // Wait a bit
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;

        // Check if still running
        let check = Command::new("ps").arg("-p").arg(pid.to_string()).output();

        if let Ok(check_output) = check {
            if check_output.status.success() && !check_output.stdout.is_empty() {
                // Still running, force kill the process group
                let _ = Command::new("kill")
                    .arg("-KILL")
                    .arg(format!("-{}", pid)) // Negative PID kills the process group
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
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;

        // Force kill if still running
        let _ = Command::new("taskkill")
            .args(&["/PID", &pid.to_string(), "/F", "/T"])
            .output();
    }

    Ok(())
}

/// Development mode: watch for file changes and automatically rebuild and install
/// Runs directly in the foreground so the user can see output and attach to it
pub async fn handle_watch(target: Option<crate::args::DevTarget>, cli_only: bool) -> Result<()> {
    // Kill any existing dev processes first
    info!(target: "kepler", "Checking for existing dev processes...");
    if let Err(e) = kill_existing_dev_processes().await {
        warn!(target: "kepler", error = %e, "Failed to kill existing dev processes, continuing anyway");
    }

    // Store PID in a file for easy tracking
    let current_pid = std::process::id();
    if let Ok(project_root) = find_project_root() {
        let pid_file = project_root.join(".kepler-watch.pid");
        if let Err(e) = std::fs::write(&pid_file, current_pid.to_string()) {
            warn!(target: "kepler", error = %e, "Could not write PID file");
        }
    }

    // Handle platform-specific dev targets
    if let Some(dev_target) = target {
        match dev_target {
            crate::args::DevTarget::Ios => {
                info!(target: "kepler", "Starting iOS simulator development");
                start_ios_dev_with_watch().await?;
                return Ok(());
            }
            crate::args::DevTarget::Android => {
                info!(target: "kepler", "Starting Android emulator development");
                start_android_dev().await?;
                // Keep the process alive and wait for it to complete or be interrupted
                wait_for_dev_process().await?;
                return Ok(());
            }
            crate::args::DevTarget::Mac => {
                info!(target: "kepler", "Starting macOS app development");
                start_mac_dev().await?;
                // Keep the process alive and wait for it to complete or be interrupted
                wait_for_dev_process().await?;
                return Ok(());
            }
        }
    }

    // Run the watch handler directly in the foreground
    // This allows the user to see output and attach to the process
    handle_watch_internal(cli_only).await
}

/// Internal watch handler - this is what runs in the subprocess
pub async fn handle_watch_internal(cli_only: bool) -> Result<()> {
    use crate::utils::install::{build_and_install_with_profile, build_kepler_with_profile};
    use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::sync::Arc;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use tokio::signal;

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
                        warn!(target: "kepler", "Received SIGTERM, shutting down gracefully");
                        shutdown_signal.store(true, Ordering::Relaxed);
                        break;
                    }
                    _ = sigint.recv() => {
                        warn!(target: "kepler", "Received SIGINT, shutting down gracefully");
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
                warn!(target: "kepler", "Received Ctrl+C, shutting down gracefully");
                shutdown_signal.store(true, Ordering::Relaxed);
            }
        });
    }

    info!(target: "kepler", "Development mode active");
    info!(target: "kepler", "Watching for file changes in src-tauri/src/");
    if cli_only {
        info!(target: "kepler", "Will automatically rebuild CLI on changes");
    } else {
        info!(target: "kepler", "Will automatically rebuild and install on changes");
    }

    // Find project root
    let project_root = find_project_root()?;
    let src_dir = project_root.join("src-tauri").join("src");

    // Start Tauri dev server (which will also start Vite)
    // Store the child process handle so we can kill it on shutdown
    let tauri_dev_handle: Arc<Mutex<Option<tokio::process::Child>>> = Arc::new(Mutex::new(None));
    let tauri_dev_handle_clone = tauri_dev_handle.clone();

    if !cli_only {
        info!(target: "kepler", "Starting Tauri dev server (includes Vite dev server)");

        // Determine npm command (npm or npm.cmd on Windows)
        let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };

        let mut tauri_cmd = Command::new(npm_cmd);
        tauri_cmd.args(&["run", "tauri:dev"]);
        tauri_cmd.current_dir(&project_root);
        tauri_cmd.stdin(Stdio::null());
        tauri_cmd.stdout(Stdio::inherit());
        tauri_cmd.stderr(Stdio::inherit());

        // CRITICAL: Stay in same process group - no exceptions
        // Don't create a new process group - keep in same group so signals work
        // Creating new process groups can make processes uninterruptible
        #[cfg(unix)]
        {
            unsafe {
                tauri_cmd.pre_exec(|| Ok(())); // Explicitly stay in same process group
            }
        }

        match tauri_cmd.spawn() {
            Ok(child) => {
                let pid = child.id().unwrap_or(0);
                info!(target: "kepler", pid = pid, "Tauri dev server started");
                *tauri_dev_handle_clone.lock().unwrap() = Some(child);
            }
            Err(e) => {
                warn!(target: "kepler", error = %e, "Failed to start Tauri dev server");
                warn!(target: "kepler", "Make sure npm is installed and 'npm install' has been run");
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

    info!(target: "kepler", path = %src_dir.display(), "Watching directory");
    info!(target: "kepler", pid = std::process::id(), "Process ID");
    info!(target: "kepler", "Press Ctrl+C to stop gracefully");

    // Debounce timer - wait for events to settle before rebuilding
    let mut last_event_time = Instant::now();
    let debounce_duration = Duration::from_millis(500);
    let mut rebuild_pending = false;

    // Build once initially (use dev profile for faster builds)
    info!(target: "kepler", "Building initial version (dev profile for speed)");
    if cli_only {
        build_kepler_with_profile(true).await?;
    } else {
        build_and_install_with_profile(true).await?;
    }

    // Event loop with signal checking
    loop {
        // Check for shutdown signal first
        if shutdown_clone.load(Ordering::Relaxed) {
            info!(target: "kepler", "Shutting down watch process");

            // Kill Tauri dev server if it's running
            if let Some(mut child) = tauri_dev_handle.lock().unwrap().take() {
                info!(target: "kepler", "Stopping Tauri dev server");
                #[cfg(unix)]
                {
                    if let Some(pid) = child.id() {
                        // Kill the process group
                        unsafe {
                            libc::killpg(pid as i32, libc::SIGTERM);
                        }
                        // Wait a bit, then force kill if needed
                        tokio::time::sleep(Duration::from_secs(2)).await;
                        if child.try_wait().is_ok() {
                            // Process already exited
                        } else {
                            unsafe {
                                libc::killpg(pid as i32, libc::SIGKILL);
                            }
                        }
                    }
                }
                #[cfg(windows)]
                {
                    let _ = child.kill().await;
                }
                info!(target: "kepler", "Tauri dev server stopped");
            }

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
                info!(target: "kepler", "Shutting down watch process");
                break;
            }
            // Check for file events
            event_result = async {
                match rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(result) => Some(result),
                    Err(mpsc::RecvTimeoutError::Timeout) => None,
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        warn!(target: "kepler", "File watcher disconnected");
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
                        warn!(target: "kepler", error = %e, "Watch error");
                        break;
                    }
                    None => {
                        // Timeout - check if we should rebuild (debounce)
                        if rebuild_pending && last_event_time.elapsed() >= debounce_duration {
                            rebuild_pending = false;
                            if let Err(e) = rebuild_on_change(cli_only).await {
                                warn!(target: "kepler", error = %e, "Rebuild error");
                                // Don't break on rebuild errors, just log them
                            }
                        }
                    }
                }
            }
        }
    }

    // Cleanup PID file on exit
    if let Ok(project_root) = find_project_root() {
        let pid_file = project_root.join(".kepler-watch.pid");
        let _ = std::fs::remove_file(&pid_file);
    }

    // Ensure Tauri dev server is killed (safety check)
    if let Some(child) = tauri_dev_handle.lock().unwrap().take() {
        #[cfg(unix)]
        {
            if let Some(pid) = child.id() {
                unsafe {
                    libc::killpg(pid as i32, libc::SIGKILL);
                }
            }
        }
        #[cfg(windows)]
        {
            let _ = child.kill().await;
        }
    }

    info!(target: "kepler", "Watch process stopped");
    Ok(())
}

/// Check if an event should trigger a rebuild
fn should_rebuild(event: &notify::Event) -> bool {
    // Only rebuild on file modifications, not on metadata changes
    matches!(
        event.kind,
        notify::EventKind::Modify(_) | notify::EventKind::Create(_) | notify::EventKind::Remove(_)
    ) && event.paths.iter().any(|p| {
        // Only watch Rust source files
        p.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext == "rs")
            .unwrap_or(false)
    })
}

/// Rebuild on file change
async fn rebuild_on_change(cli_only: bool) -> Result<()> {
    use crate::utils::install::{build_and_install_with_profile, build_kepler_with_profile};
    use std::time::Instant;

    info!(target: "kepler", "File change detected, rebuilding");
    let start = Instant::now();

    // Use dev profile for faster rebuilds during development
    if cli_only {
        build_kepler_with_profile(true).await?;
        let elapsed = start.elapsed().as_secs_f64();
        info!(target: "kepler", duration_secs = elapsed, "Rebuild complete");
    } else {
        build_and_install_with_profile(true).await?;
        let elapsed = start.elapsed().as_secs_f64();
        info!(target: "kepler", duration_secs = elapsed, "Rebuild and install complete");
    }

    Ok(())
}

/// Start iOS simulator development with file watching and auto-reinstall
async fn start_ios_dev_with_watch() -> Result<()> {
    use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
    use std::process::Command as StdCommand;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::sync::Arc;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use tokio::signal;

    let project_root = find_project_root()?;
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };

    // Set up signal handlers for graceful shutdown
    let shutdown = Arc::new(AtomicBool::new(false));
    let shutdown_clone = shutdown.clone();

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

            loop {
                tokio::select! {
                    _ = sigterm.recv() => {
                        warn!(target: "kepler", "Received SIGTERM, shutting down gracefully");
                        shutdown_signal.store(true, Ordering::Relaxed);
                        break;
                    }
                    _ = sigint.recv() => {
                        warn!(target: "kepler", "Received SIGINT, shutting down gracefully");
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
                warn!(target: "kepler", "Received Ctrl+C, shutting down gracefully");
                shutdown_signal.store(true, Ordering::Relaxed);
            }
        });
    }

    info!(target: "kepler", "Starting iOS simulator development with file watching");

    // Start iOS Simulator
    info!(target: "kepler", "Starting iOS Simulator");
    let boot_result = StdCommand::new("xcrun")
        .args(&["simctl", "boot", "iPhone 15 Pro"])
        .output();

    match boot_result {
        Ok(output) => {
            if output.status.success() {
                info!(target: "kepler", "iOS Simulator booted successfully");
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                // If already booted, that's fine
                if stderr.contains("already booted") {
                    info!(target: "kepler", "iOS Simulator already running");
                } else {
                    warn!(target: "kepler", stderr = %stderr, "Failed to boot simulator, trying to open Simulator app");
                    // Try opening the Simulator app directly
                    let _ = StdCommand::new("open").arg("-a").arg("Simulator").output();
                }
            }
        }
        Err(e) => {
            warn!(target: "kepler", error = %e, "Failed to boot simulator via xcrun, trying to open Simulator app");
            let _ = StdCommand::new("open").arg("-a").arg("Simulator").output();
        }
    }

    // Start Vite dev server
    info!(target: "kepler", "Starting Vite dev server");
    let vite_handle: Arc<Mutex<Option<tokio::process::Child>>> = Arc::new(Mutex::new(None));
    let vite_handle_clone = vite_handle.clone();

    let mut vite_cmd = Command::new(npm_cmd);
    vite_cmd.arg("run").arg("dev");
    vite_cmd.current_dir(&project_root);
    vite_cmd.stdin(Stdio::null());
    vite_cmd.stdout(Stdio::inherit());
    vite_cmd.stderr(Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            vite_cmd.pre_exec(|| Ok(()));
        }
    }

    match vite_cmd.spawn() {
        Ok(child) => {
            let pid = child.id().unwrap_or(0);
            info!(target: "kepler", pid = pid, "Vite dev server started");
            *vite_handle_clone.lock().unwrap() = Some(child);
        }
        Err(e) => {
            warn!(target: "kepler", error = %e, "Failed to start Vite dev server");
        }
    }

    // Watch for file changes
    let src_dir = project_root.join("src-tauri").join("src");
    if !src_dir.exists() {
        anyhow::bail!("Source directory not found: {:?}", src_dir);
    }

    let (tx, rx) = mpsc::channel();
    let mut watcher =
        RecommendedWatcher::new(tx, Config::default()).context("Failed to create file watcher")?;

    watcher
        .watch(&src_dir, RecursiveMode::Recursive)
        .context("Failed to start watching directory")?;

    info!(target: "kepler", path = %src_dir.display(), "Watching directory for changes");
    info!(target: "kepler", "Press Ctrl+C to stop");

    // Build and install initially
    info!(target: "kepler", "Building and installing initial version");
    build_and_install_ios_app(&project_root).await?;

    // Debounce timer
    let mut last_event_time = Instant::now();
    let debounce_duration = Duration::from_millis(500);
    let mut rebuild_pending = false;

    // Event loop
    loop {
        if shutdown_clone.load(Ordering::Relaxed) {
            info!(target: "kepler", "Shutting down iOS dev process");
            break;
        }

        tokio::select! {
            _ = async {
                while !shutdown_clone.load(Ordering::Relaxed) {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            } => {
                break;
            }
            event_result = async {
                match rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(result) => Some(result),
                    Err(mpsc::RecvTimeoutError::Timeout) => None,
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        warn!(target: "kepler", "File watcher disconnected");
                        Some(Err(notify::Error::generic("File watcher disconnected")))
                    }
                }
            } => {
                match event_result {
                    Some(Ok(event)) => {
                        if should_rebuild(&event) {
                            last_event_time = Instant::now();
                            rebuild_pending = true;
                        }
                    }
                    Some(Err(e)) => {
                        warn!(target: "kepler", error = %e, "Watch error");
                        break;
                    }
                    None => {
                        if rebuild_pending && last_event_time.elapsed() >= debounce_duration {
                            rebuild_pending = false;
                            info!(target: "kepler", "File change detected, rebuilding and reinstalling");
                            if let Err(e) = build_and_install_ios_app(&project_root).await {
                                warn!(target: "kepler", error = %e, "Rebuild/reinstall error");
                            }
                        }
                    }
                }
            }
        }
    }

    // Cleanup
    if let Some(mut child) = vite_handle.lock().unwrap().take() {
        let _ = child.kill().await;
    }

    info!(target: "kepler", "iOS dev process stopped");
    Ok(())
}

/// Build and install iOS app to simulator
async fn build_and_install_ios_app(project_root: &std::path::PathBuf) -> Result<()> {
    use std::time::Instant;

    let start = Instant::now();

    info!(target: "kepler", "Building and installing iOS app");

    // Use tauri dev to build and install (it handles the app bundle creation and installation)
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let mut tauri_dev_cmd = Command::new(npm_cmd);
    tauri_dev_cmd
        .arg("run")
        .arg("tauri")
        .arg("dev")
        .arg("--")
        .arg("--target")
        .arg("aarch64-apple-ios");
    tauri_dev_cmd.current_dir(&project_root);
    tauri_dev_cmd.stdout(Stdio::inherit());
    tauri_dev_cmd.stderr(Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            tauri_dev_cmd.pre_exec(|| Ok(()));
        }
    }

    // Run tauri dev to build and install (this will exit after install)
    let tauri_status = tauri_dev_cmd
        .status()
        .await
        .context("Failed to run tauri dev for iOS")?;

    if !tauri_status.success() {
        anyhow::bail!("Failed to build and install iOS app");
    }

    let elapsed = start.elapsed().as_secs_f64();
    info!(target: "kepler", duration_secs = elapsed, "Build and install complete");

    Ok(())
}

/// Start Android emulator development (interruptible)
async fn start_android_dev() -> Result<()> {
    let project_root = find_project_root()?;
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };

    info!(target: "kepler", "Starting Android emulator development");

    let mut cmd = Command::new(npm_cmd);
    cmd.arg("run").arg("tauri").arg("dev");
    cmd.arg("--").arg("--target").arg("aarch64-linux-android");
    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());
    cmd.stdin(std::process::Stdio::null());

    // CRITICAL: Don't create new process groups - keep in same group so signals work
    #[cfg(unix)]
    {
        unsafe {
            cmd.pre_exec(|| {
                // Ensure we stay in the same process group
                Ok(())
            });
        }
    }

    // Spawn the process
    let child = cmd.spawn().context("Failed to start Android dev")?;
    let pid = child.id().unwrap_or(0);
    info!(target: "kepler", pid = pid, "Android dev process started");

    // Store PID for tracking
    if let Ok(project_root) = find_project_root() {
        let pid_file = project_root.join(".kepler-android-dev.pid");
        let _ = std::fs::write(&pid_file, pid.to_string());
    }

    // Store child handle globally so we can wait for it
    {
        let mut handle = DEV_PROCESS_HANDLE.lock().unwrap();
        *handle = Some(child);
    }

    info!(target: "kepler", "Android dev is running. Use Ctrl+C to stop.");
    Ok(())
}

/// Start macOS app development (interruptible)
async fn start_mac_dev() -> Result<()> {
    let project_root = find_project_root()?;
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };

    info!(target: "kepler", "Starting macOS app development");

    let mut cmd = Command::new(npm_cmd);
    cmd.arg("run").arg("tauri").arg("dev");
    // For macOS, we can use the default target or specify
    // x86_64-apple-darwin for Intel, aarch64-apple-darwin for Apple Silicon
    #[cfg(target_arch = "x86_64")]
    cmd.arg("--").arg("--target").arg("x86_64-apple-darwin");
    #[cfg(target_arch = "aarch64")]
    cmd.arg("--").arg("--target").arg("aarch64-apple-darwin");
    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());
    cmd.stdin(std::process::Stdio::null());

    // CRITICAL: Don't create new process groups - keep in same group so signals work
    #[cfg(unix)]
    {
        unsafe {
            cmd.pre_exec(|| {
                // Ensure we stay in the same process group
                Ok(())
            });
        }
    }

    // Spawn the process
    let child = cmd.spawn().context("Failed to start macOS dev")?;
    let pid = child.id().unwrap_or(0);
    info!(target: "kepler", pid = pid, "macOS dev process started");

    // Store PID for tracking
    if let Ok(project_root) = find_project_root() {
        let pid_file = project_root.join(".kepler-mac-dev.pid");
        let _ = std::fs::write(&pid_file, pid.to_string());
    }

    // Store child handle globally so we can wait for it
    {
        let mut handle = DEV_PROCESS_HANDLE.lock().unwrap();
        *handle = Some(child);
    }

    info!(target: "kepler", "macOS dev is running. Use Ctrl+C to stop.");
    Ok(())
}

/// Wait for dev process to complete or be interrupted (interruptible)
/// CRITICAL: This function ensures processes can be killed and never go into uninterruptible sleep
async fn wait_for_dev_process() -> Result<()> {
    use std::process::Command as StdCommand;
    use tokio::signal;

    // Get the child process handle
    let child_opt = DEV_PROCESS_HANDLE.lock().unwrap().take();

    if let Some(mut child) = child_opt {
        let pid = child.id().unwrap_or(0);
        info!(target: "kepler", pid = pid, "Waiting for dev process (interruptible with Ctrl+C)");

        // Wait for the process, but allow interruption with Ctrl+C
        // CRITICAL: We must kill the entire process tree to prevent uninterruptible sleep
        let result = tokio::select! {
            status = child.wait() => {
                match status {
                    Ok(s) => {
                        if s.success() {
                            // For iOS/Android, tauri dev might exit after installing to simulator
                            // This is normal - the app is installed and running in the simulator
                            info!(target: "kepler", "Dev process completed - app installed to simulator/emulator");
                            info!(target: "kepler", "The app should now be running in the simulator/emulator");
                            Ok(())
                        } else {
                            anyhow::bail!("Dev process exited with error code: {}", s.code().unwrap_or(1));
                        }
                    }
                    Err(e) => {
                        anyhow::bail!("Failed to wait for dev process: {}", e);
                    }
                }
            }
            _ = signal::ctrl_c() => {
                warn!(target: "kepler", pid = pid, "Received Ctrl+C, killing dev process and all children");

                // CRITICAL: Kill the entire process tree to prevent uninterruptible sleep
                // First try graceful kill
                let _ = child.kill().await;

                #[cfg(unix)]
                {
                    // Kill the process group (negative PID) to kill all children
                    // This prevents processes from going into uninterruptible sleep
                    let _ = StdCommand::new("kill")
                        .arg("-TERM")
                        .arg(format!("-{}", pid))
                        .output();

                    // Wait a moment for graceful shutdown
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

                    // Force kill if still running
                    let _ = StdCommand::new("kill")
                        .arg("-KILL")
                        .arg(format!("-{}", pid))
                        .output();

                    // Also kill by PID directly
                    let _ = StdCommand::new("kill")
                        .arg("-KILL")
                        .arg(pid.to_string())
                        .output();

                    // Kill all child processes
                    let _ = StdCommand::new("pkill")
                        .arg("-9")
                        .arg("-P")
                        .arg(pid.to_string())
                        .output();
                }

                #[cfg(windows)]
                {
                    // On Windows, kill the process tree
                    let _ = StdCommand::new("taskkill")
                        .args(&["/PID", &pid.to_string(), "/T", "/F"])
                        .output();
                }

                anyhow::bail!("Dev process interrupted by user");
            }
        };

        // Clean up PID file
        if let Ok(project_root) = find_project_root() {
            let _ = std::fs::remove_file(project_root.join(".kepler-ios-dev.pid"));
            let _ = std::fs::remove_file(project_root.join(".kepler-android-dev.pid"));
            let _ = std::fs::remove_file(project_root.join(".kepler-mac-dev.pid"));
        }

        result
    } else {
        // No process to wait for
        Ok(())
    }
}

/// Find project root directory
fn find_project_root() -> Result<std::path::PathBuf> {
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

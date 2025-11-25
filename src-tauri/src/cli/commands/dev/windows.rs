// Windows app development - runs in Windows Docker container
use super::common::{find_project_root, kill_port_processes};
use crate::utils::wait_for_process_with_timeout;
use anyhow::{Context, Result};
use std::process::{Command as StdCommand, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;
use tokio::signal;
use tracing::{info, warn};

/// Start Windows app development - builds and runs in Windows container
pub async fn start_windows_dev(port: u16) -> Result<()> {
    // Set port environment variables
    std::env::set_var("VITE_PORT", port.to_string());
    std::env::set_var("TAURI_DEV_PORT", port.to_string());

    info!(target: "windows", port = port, "Starting Windows app development in Docker container");

    // Check if we're on Windows - if so, we can run natively
    #[cfg(target_os = "windows")]
    {
        return start_windows_dev_native(port).await;
    }

    // On non-Windows, use Docker container
    #[cfg(not(target_os = "windows"))]
    {
        start_windows_dev_docker(port).await
    }
}

/// Start Windows dev natively (on Windows host)
#[cfg(target_os = "windows")]
async fn start_windows_dev_native(port: u16) -> Result<()> {
    let project_root = find_project_root()?;
    let npm_cmd = "npm.cmd";

    info!(target: "windows", port = port, "Building and running Windows app natively");

    let mut cmd = Command::new(npm_cmd);
    cmd.arg("run").arg("tauri").arg("dev");
    cmd.arg("--").arg("--target").arg("x86_64-pc-windows-msvc");
    cmd.env("VITE_PORT", port.to_string());
    cmd.env("TAURI_DEV_PORT", port.to_string());
    cmd.current_dir(&project_root);
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());
    cmd.stdin(Stdio::null());

    let timeout = Duration::from_secs(120 * 60); // 120 minutes
    let status = wait_for_process_with_timeout(cmd, "tauri dev windows", timeout).await?;

    if !status.success() {
        anyhow::bail!("Windows dev failed");
    }

    Ok(())
}

/// Start Windows dev in Docker container (cross-platform)
/// Builds the app first, then installs it in a Windows Docker container for verification
#[cfg(not(target_os = "windows"))]
async fn start_windows_dev_docker(port: u16) -> Result<()> {
    let project_root = find_project_root()?;

    // First, build the Windows app using cross-compilation
    info!(target: "windows", "Building Windows app for verification...");
    // Call the build handler directly
    use crate::args::BuildTarget;
    use crate::commands::build::handle_build;
    handle_build(Some(BuildTarget::Windows), false, true, false, false).await?;

    // Find the built installer/executable
    let installer_path = project_root
        .join("src-tauri")
        .join("target")
        .join("x86_64-pc-windows-msvc")
        .join("debug")
        .join("bundle")
        .join("nsis");

    // Look for .exe installer
    let installer = std::fs::read_dir(&installer_path).ok().and_then(|dir| {
        dir.filter_map(|e| e.ok())
            .find(|e| {
                e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext == "exe")
                    .unwrap_or(false)
            })
            .map(|e| e.path())
    });

    if installer.is_none() {
        warn!(target: "windows", "Windows installer not found, attempting to build in container instead");
        // Fall through to container-based build
    }

    // Kill any existing processes on this port
    kill_port_processes(port).await;
    tokio::time::sleep(Duration::from_millis(500)).await;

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
                        warn!(target: "windows", "Received SIGTERM, shutting down gracefully");
                        shutdown_signal.store(true, Ordering::Relaxed);
                        break;
                    }
                    _ = sigint.recv() => {
                        warn!(target: "windows", "Received SIGINT, shutting down gracefully");
                        shutdown_signal.store(true, Ordering::Relaxed);
                        break;
                    }
                }
            }
        });
    }

    // Container name
    let container_name = "kepler-windows-dev";

    // Stop and remove existing container if it exists
    info!(target: "windows", "Cleaning up existing container if present");
    let _ = StdCommand::new("docker")
        .args(&["stop", &container_name])
        .output();
    let _ = StdCommand::new("docker")
        .args(&["rm", &container_name])
        .output();

    // Check if Docker Desktop with Windows containers is available
    // Note: Windows containers require Windows host or special setup
    info!(target: "windows", "Checking for Windows container support...");

    // Try to use mcr.microsoft.com/windows/servercore:ltsc2022 or similar
    // For cross-platform, we'll use a Linux-based approach with Wine or similar
    // Actually, for Tauri Windows builds, we need the actual Windows SDK
    // So we'll use a Windows Server Core image if available

    // Pull Windows Server Core image
    info!(target: "windows", "Pulling Windows Server Core image (this may take a while)...");
    let mut docker_pull = Command::new("docker");
    docker_pull
        .arg("pull")
        .arg("--platform")
        .arg("windows/amd64")
        .arg("mcr.microsoft.com/windows/servercore:ltsc2022");
    docker_pull.stdout(Stdio::inherit());
    docker_pull.stderr(Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            docker_pull.pre_exec(|| Ok(()));
        }
    }

    // Note: Windows containers may not work on non-Windows hosts
    // If pull fails, we'll fall back to a warning
    let pull_status = docker_pull.status().await;

    if pull_status.is_err() || !pull_status.as_ref().unwrap().success() {
        warn!(target: "windows", "Windows containers may not be available on this platform");
        warn!(target: "windows", "Windows containers require Windows host or Docker Desktop with Windows containers enabled");
        warn!(target: "windows", "Falling back to native build attempt (may fail without Windows SDK)");

        // Fall back to native attempt
        return start_windows_dev_native_fallback(port).await;
    }

    // Create Dockerfile for Windows dev container
    let dockerfile_content = format!(
        r#"# Use Windows Server Core as base
FROM mcr.microsoft.com/windows/servercore:ltsc2022

# Install Chocolatey
RUN powershell -Command "Set-ExecutionPolicy Bypass -Scope Process -Force; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))"

# Install build tools
RUN choco install -y git nodejs-lts rust visualstudio2022buildtools --params "/Features:Microsoft.VisualStudio.Workload.VCTools"

# Install Rust target
RUN rustup target add x86_64-pc-windows-msvc

# Set working directory
WORKDIR C:\workspace

# Expose app port
EXPOSE {}

# Keep container running
CMD ["cmd", "/c", "timeout /t 86400"]
"#,
        port
    );

    let dockerfile_path = project_root.join("Dockerfile.windows-dev");
    std::fs::write(&dockerfile_path, dockerfile_content).context("Failed to write Dockerfile")?;

    // Build the dev container
    info!(target: "windows", "Building Windows dev container (this may take a while)...");
    let mut docker_build = Command::new("docker");
    docker_build
        .arg("build")
        .arg("--platform")
        .arg("windows/amd64")
        .arg("-t")
        .arg("kepler-windows-dev")
        .arg("-f")
        .arg(&dockerfile_path);
    docker_build.current_dir(&project_root);
    docker_build.stdout(Stdio::inherit());
    docker_build.stderr(Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            docker_build.pre_exec(|| Ok(()));
        }
    }

    let build_status = docker_build
        .status()
        .await
        .context("Failed to build dev container")?;

    if !build_status.success() {
        warn!(target: "windows", "Failed to build Windows container, falling back to native build");
        return start_windows_dev_native_fallback(port).await;
    }

    // Run the container with volume mounts and port forwarding
    info!(target: "windows", "Starting Windows dev container");
    let mut docker_run = StdCommand::new("docker");
    docker_run
        .arg("run")
        .arg("-d")
        .arg("--name")
        .arg(&container_name)
        .arg("--platform")
        .arg("windows/amd64")
        .arg("-p")
        .arg(format!("{}:{}", port, port))
        .arg("-v")
        .arg(format!("{}:C:\\workspace", project_root.display()))
        .arg("-e")
        .arg(format!("VITE_PORT={}", port))
        .arg("-e")
        .arg(format!("TAURI_DEV_PORT={}", port))
        .arg("kepler-windows-dev");

    docker_run.current_dir(&project_root);
    docker_run.stdout(Stdio::inherit());
    docker_run.stderr(Stdio::inherit());

    let run_output = docker_run
        .output()
        .context("Failed to start dev container")?;

    if !run_output.status.success() {
        let stderr = String::from_utf8_lossy(&run_output.stderr);
        warn!(target: "windows", "Failed to start Windows container: {}", stderr);
        warn!(target: "windows", "Falling back to native build attempt");
        return start_windows_dev_native_fallback(port).await;
    }

    info!(target: "windows", container = %container_name, "Container started");
    info!(target: "windows", "Press Ctrl+C to stop the container");

    // Wait a moment for container to start
    tokio::time::sleep(Duration::from_secs(5)).await;

    // If we have a built installer, install it in the container
    if let Some(installer) = &installer {
        info!(target: "windows", "Installing Windows app in container for verification...");
        let installer_name = installer
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("kepler-setup.exe");

        // Copy installer to container
        let mut docker_cp = StdCommand::new("docker");
        docker_cp
            .arg("cp")
            .arg(installer)
            .arg(format!("{}:C:\\{}", container_name, installer_name));

        let cp_output = docker_cp
            .output()
            .context("Failed to copy installer to container")?;
        if !cp_output.status.success() {
            warn!(target: "windows", "Failed to copy installer to container, continuing with dev mode");
        } else {
            // Install the app in the container
            info!(target: "windows", "Running installer in container...");
            let mut docker_exec = Command::new("docker");
            docker_exec
                .arg("exec")
                .arg(&container_name)
                .arg("powershell")
                .arg("-Command")
                .arg(format!(
                    "Start-Process -FilePath 'C:\\{}' -ArgumentList '/S' -Wait -NoNewWindow",
                    installer_name
                ));
            docker_exec.current_dir(&project_root);
            docker_exec.stdout(Stdio::inherit());
            docker_exec.stderr(Stdio::inherit());

            #[cfg(unix)]
            {
                unsafe {
                    docker_exec.pre_exec(|| Ok(()));
                }
            }

            let install_status = docker_exec
                .status()
                .await
                .context("Failed to install app in container")?;

            if install_status.success() {
                info!(target: "windows", "✓ Windows app installed in container");
                info!(target: "windows", "App is ready for verification in the container");

                // Keep container running for verification
                info!(target: "windows", "Container is running. You can verify the app installation.");
                info!(target: "windows", "Press Ctrl+C to stop the container");

                // Wait for shutdown signal
                loop {
                    if shutdown_clone.load(Ordering::Relaxed) {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }

                // Cleanup and return
                info!(target: "windows", "Stopping and removing container");
                let _ = StdCommand::new("docker")
                    .args(&["stop", &container_name])
                    .output();
                let _ = StdCommand::new("docker")
                    .args(&["rm", &container_name])
                    .output();
                let _ = std::fs::remove_file(&dockerfile_path);
                return Ok(());
            } else {
                warn!(target: "windows", "Failed to install app, falling back to dev mode");
            }
        }
    }

    // If no installer or installation failed, run dev mode
    if installer.is_none() {
        // Install npm dependencies
        info!(target: "windows", "Installing dependencies in container...");
        let mut npm_install = Command::new("docker");
        npm_install
            .arg("exec")
            .arg(&container_name)
            .arg("powershell")
            .arg("-Command")
            .arg("cd C:\\workspace; npm install");
        npm_install.current_dir(&project_root);
        npm_install.stdout(Stdio::inherit());
        npm_install.stderr(Stdio::inherit());

        #[cfg(unix)]
        {
            unsafe {
                npm_install.pre_exec(|| Ok(()));
            }
        }

        let npm_status = npm_install
            .status()
            .await
            .context("Failed to install npm dependencies")?;

        if !npm_status.success() {
            anyhow::bail!("Failed to install npm dependencies");
        }

        // Run tauri dev in the container
        info!(target: "windows", "Starting Tauri dev server in container...");
        let mut tauri_dev = Command::new("docker");
        tauri_dev
            .arg("exec")
            .arg("-e")
            .arg(format!("VITE_PORT={}", port))
            .arg("-e")
            .arg(format!("TAURI_DEV_PORT={}", port))
            .arg(&container_name)
            .arg("powershell")
            .arg("-Command")
            .arg(format!(
                "cd C:\\workspace; npm run tauri dev -- --target x86_64-pc-windows-msvc"
            ));
        tauri_dev.current_dir(&project_root);
        tauri_dev.stdout(Stdio::inherit());
        tauri_dev.stderr(Stdio::inherit());

        #[cfg(unix)]
        {
            unsafe {
                tauri_dev.pre_exec(|| Ok(()));
            }
        }

        // Run tauri dev with timeout
        let timeout = Duration::from_secs(120 * 60); // 120 minutes
        let tauri_dev_handle = {
            let child = tauri_dev.spawn().context("Failed to spawn tauri dev")?;
            tokio::spawn(async move {
                wait_for_process_with_timeout(child, "tauri dev windows", timeout).await
            })
        };

        // Monitor for shutdown or build completion
        loop {
            if shutdown_clone.load(Ordering::Relaxed) {
                info!(target: "windows", "Shutting down Windows dev container");
                let _ = StdCommand::new("docker")
                    .args(&["stop", &container_name])
                    .output();
                let _ = StdCommand::new("docker")
                    .args(&["rm", &container_name])
                    .output();
                let _ = std::fs::remove_file(&dockerfile_path);
                break;
            }

            // Check if tauri dev completed
            if tauri_dev_handle.is_finished() {
                match tauri_dev_handle.await {
                    Ok(Ok(status)) if status.success() => {
                        info!(target: "windows", "Tauri dev server stopped");
                        break;
                    }
                    Ok(Ok(_)) => {
                        warn!(target: "windows", "Tauri dev server exited with error");
                        break;
                    }
                    Ok(Err(e)) => {
                        warn!(target: "windows", error = %e, "Tauri dev error");
                        break;
                    }
                    Err(e) => {
                        warn!(target: "windows", error = %e, "Tauri dev task error");
                        break;
                    }
                }
            }

            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    // Cleanup
    info!(target: "windows", "Stopping and removing container");
    let _ = StdCommand::new("docker")
        .args(&["stop", &container_name])
        .output();
    let _ = StdCommand::new("docker")
        .args(&["rm", &container_name])
        .output();
    let _ = std::fs::remove_file(&dockerfile_path);

    info!(target: "windows", "Windows dev process stopped");
    Ok(())
}

/// Fallback to native build attempt (may fail without Windows SDK)
#[cfg(not(target_os = "windows"))]
async fn start_windows_dev_native_fallback(port: u16) -> Result<()> {
    let project_root = find_project_root()?;
    let npm_cmd = "npm";

    warn!(target: "windows", "Attempting native build (may fail without Windows SDK)");

    let mut cmd = Command::new(npm_cmd);
    cmd.arg("run").arg("tauri").arg("dev");
    cmd.arg("--").arg("--target").arg("x86_64-pc-windows-msvc");
    cmd.env("VITE_PORT", port.to_string());
    cmd.env("TAURI_DEV_PORT", port.to_string());
    cmd.current_dir(&project_root);
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());
    cmd.stdin(Stdio::null());

    let timeout = Duration::from_secs(120 * 60);
    let child = cmd.spawn().context("Failed to spawn tauri dev")?;
    let status = wait_for_process_with_timeout(child, "tauri dev windows", timeout).await?;

    if !status.success() {
        anyhow::bail!("Windows dev failed. Windows containers require Windows host or Docker Desktop with Windows containers enabled.");
    }

    Ok(())
}

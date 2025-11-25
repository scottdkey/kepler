// Linux app development - runs in Debian Docker container with desktop environment
use super::common::{find_project_root, kill_port_processes};
use anyhow::{Context, Result};
use std::process::{Command as StdCommand, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::process::Command;
use tokio::signal;
use tracing::{info, warn};

/// Start Linux app development - builds and runs in Debian container with desktop
pub async fn start_linux_dev(port: u16, arch: &str) -> Result<()> {
    let project_root = find_project_root()?;

    // Set port environment variables
    std::env::set_var("VITE_PORT", port.to_string());
    std::env::set_var("TAURI_DEV_PORT", port.to_string());

    // Map architecture to Rust target and Debian platform
    let (rust_target, debian_platform, docker_platform) = match arch {
        "x86_64" | "amd64" => (
            "x86_64-unknown-linux-gnu",
            "amd64",
            "linux/amd64",
        ),
        "aarch64" | "arm64" => (
            "aarch64-unknown-linux-gnu",
            "arm64",
            "linux/arm64",
        ),
        "armv7" | "armhf" => (
            "armv7-unknown-linux-gnueabihf",
            "armhf",
            "linux/arm/v7",
        ),
        "i686" | "i386" => (
            "i686-unknown-linux-gnu",
            "i386",
            "linux/386",
        ),
        _ => {
            anyhow::bail!("Unsupported architecture: {}. Supported: x86_64, aarch64, armv7, i686", arch);
        }
    };

    info!(target: "linux", 
        port = port, 
        arch = arch, 
        rust_target = rust_target,
        "Starting Linux app development in Debian container");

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
                        warn!(target: "linux", "Received SIGTERM, shutting down gracefully");
                        shutdown_signal.store(true, Ordering::Relaxed);
                        break;
                    }
                    _ = sigint.recv() => {
                        warn!(target: "linux", "Received SIGINT, shutting down gracefully");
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
                warn!(target: "linux", "Received Ctrl+C, shutting down gracefully");
                shutdown_signal.store(true, Ordering::Relaxed);
            }
        });
    }

    // Container name
    let container_name = format!("kepler-linux-dev-{}", arch);

    // Stop and remove existing container if it exists
    info!(target: "linux", "Cleaning up existing container if present");
    let _ = StdCommand::new("docker")
        .args(&["stop", &container_name])
        .output();
    let _ = StdCommand::new("docker")
        .args(&["rm", &container_name])
        .output();

    // Pull Debian image for the target architecture
    info!(target: "linux", "Pulling Debian image for {}", debian_platform);
    let mut docker_pull = Command::new("docker");
    docker_pull
        .arg("pull")
        .arg("--platform")
        .arg(docker_platform)
        .arg(format!("debian:bookworm-slim"));
    docker_pull.stdout(Stdio::inherit());
    docker_pull.stderr(Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            docker_pull.pre_exec(|| Ok(()));
        }
    }

    let pull_status = docker_pull
        .status()
        .await
        .context("Failed to pull Debian image")?;

    if !pull_status.success() {
        anyhow::bail!("Failed to pull Debian image");
    }

    // Create Dockerfile for the dev container with desktop environment
    let dockerfile_content = format!(
        r#"FROM debian:bookworm-slim

# Set platform
ARG TARGETPLATFORM
ARG BUILDPLATFORM

# Install dependencies for building and running Tauri app
RUN apt-get update && apt-get install -y \
    curl \
    wget \
    git \
    build-essential \
    pkg-config \
    libssl-dev \
    libgtk-3-dev \
    libwebkit2gtk-4.1-dev \
    libappindicator3-dev \
    librsvg2-dev \
    patchelf \
    xvfb \
    x11vnc \
    fluxbox \
    xterm \
    && rm -rf /var/lib/apt/lists/*

# Install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:$PATH"

# Install Node.js
RUN curl -fsSL https://deb.nodesource.com/setup_20.x | bash - \
    && apt-get install -y nodejs

# Set working directory
WORKDIR /workspace

# Expose VNC port (for desktop access)
EXPOSE 5900

# Expose app port
EXPOSE {}

# Start VNC server and keep container running
CMD ["sh", "-c", "Xvfb :99 -screen 0 1024x768x24 & export DISPLAY=:99 && fluxbox & x11vnc -display :99 -nopw -listen localhost -xkb -forever -shared & tail -f /dev/null"]
"#,
        port
    );

    let dockerfile_path = project_root.join("Dockerfile.linux-dev");
    std::fs::write(&dockerfile_path, dockerfile_content)
        .context("Failed to write Dockerfile")?;

    // Build the dev container
    info!(target: "linux", "Building Linux dev container");
    let mut docker_build = Command::new("docker");
    docker_build
        .arg("build")
        .arg("--platform")
        .arg(docker_platform)
        .arg("-t")
        .arg(format!("kepler-linux-dev:{}", arch))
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
        anyhow::bail!("Failed to build dev container");
    }

    // Run the container with volume mounts and port forwarding
    info!(target: "linux", "Starting Linux dev container");
    let mut docker_run = StdCommand::new("docker");
    docker_run
        .arg("run")
        .arg("-d")
        .arg("--name")
        .arg(&container_name)
        .arg("--platform")
        .arg(docker_platform)
        .arg("-p")
        .arg(format!("{}:{}", port, port)) // Vite dev server
        .arg("-p")
        .arg(format!("{}:5900", port + 100)) // VNC port (port + 100)
        .arg("-v")
        .arg(format!("{}:/workspace", project_root.display()))
        .arg("-e")
        .arg(format!("VITE_PORT={}", port))
        .arg("-e")
        .arg(format!("TAURI_DEV_PORT={}", port))
        .arg("-e")
        .arg(format!("RUST_TARGET={}", rust_target))
        .arg("--shm-size=2g") // Increase shared memory for building
        .arg(format!("kepler-linux-dev:{}", arch));

    docker_run.current_dir(&project_root);
    docker_run.stdout(Stdio::inherit());
    docker_run.stderr(Stdio::inherit());

    let run_output = docker_run
        .output()
        .context("Failed to start dev container")?;

    if !run_output.status.success() {
        let stderr = String::from_utf8_lossy(&run_output.stderr);
        anyhow::bail!("Failed to start dev container: {}", stderr);
    }

    info!(target: "linux", container = %container_name, "Container started");
    info!(target: "linux", "VNC access: vnc://localhost:{} (password: none)", port + 100);
    info!(target: "linux", "Desktop environment is running. Connect via VNC to see the desktop.");
    info!(target: "linux", "Press Ctrl+C to stop the container");

    // Wait a moment for container to start
    tokio::time::sleep(Duration::from_secs(2)).await;

    // Build and run the app inside the container
    info!(target: "linux", "Installing dependencies and building app in container...");
    
    // First, install npm dependencies
    let mut npm_install = Command::new("docker");
    npm_install
        .arg("exec")
        .arg("-e")
        .arg("DISPLAY=:99")
        .arg(&container_name)
        .arg("sh")
        .arg("-c")
        .arg("cd /workspace && npm install");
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

    // Now run tauri dev in the container
    info!(target: "linux", "Starting Tauri dev server in container...");
    let mut tauri_dev = Command::new("docker");
    tauri_dev
        .arg("exec")
        .arg("-e")
        .arg("DISPLAY=:99")
        .arg("-e")
        .arg(format!("VITE_PORT={}", port))
        .arg("-e")
        .arg(format!("TAURI_DEV_PORT={}", port))
        .arg(&container_name)
        .arg("sh")
        .arg("-c")
        .arg(format!(
            "export PATH=/root/.cargo/bin:$PATH && cd /workspace && npm run tauri dev -- --target {}",
            rust_target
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

    // Run tauri dev in background task using utility function
    // Use very long timeout (120 minutes) since dev servers run indefinitely
    // The utility will still respond to signals immediately
    let timeout = Duration::from_secs(120 * 60); // 120 minutes = 2 hours
    let tauri_dev_handle = {
        use crate::utils::wait_for_process_with_timeout;
        let child = tauri_dev.spawn().context("Failed to spawn tauri dev")?;
        tokio::spawn(async move {
            // Utility will handle signals and killing
            wait_for_process_with_timeout(child, "tauri dev linux", timeout).await
        })
    };

    // Monitor for shutdown or build completion
    loop {
        if shutdown_clone.load(Ordering::Relaxed) {
            info!(target: "linux", "Shutting down Linux dev container");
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
                    info!(target: "linux", "Tauri dev server stopped");
                    break;
                }
                Ok(Ok(_)) => {
                    warn!(target: "linux", "Tauri dev server exited with error");
                    break;
                }
                Ok(Err(e)) => {
                    warn!(target: "linux", error = %e, "Tauri dev error");
                    break;
                }
                Err(e) => {
                    warn!(target: "linux", error = %e, "Tauri dev task error");
                    break;
                }
            }
        }

        tokio::time::sleep(Duration::from_millis(500)).await;
    }

    // Cleanup
    info!(target: "linux", "Stopping and removing container");
    let _ = StdCommand::new("docker")
        .args(&["stop", &container_name])
        .output();
    let _ = StdCommand::new("docker")
        .args(&["rm", &container_name])
        .output();
    let _ = std::fs::remove_file(&dockerfile_path);

    info!(target: "linux", "Linux dev process stopped");
    Ok(())
}

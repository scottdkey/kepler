// Agent development (Docker container)
use super::common::{find_project_root, kill_port_processes};
use crate::utils::{
    get_default_timeout, spawn_and_wait_with_timeout, wait_for_process_with_timeout,
};
use anyhow::{Context, Result};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use tracing::{info, warn};

/// Start agent development - runs the agent in a Docker container with hot reloading
pub async fn start_agent_dev(port: u16, no_ui: bool) -> Result<()> {
    let project_root = find_project_root()?;

    // Set port environment variables
    std::env::set_var("VITE_PORT", port.to_string());
    std::env::set_var("TAURI_DEV_PORT", port.to_string());
    std::env::set_var("KEPLER_UI_PORT", port.to_string());
    if no_ui {
        std::env::set_var("KEPLER_UI_ENABLED", "false");
    } else {
        std::env::set_var("KEPLER_UI_ENABLED", "true");
    }

    info!(target: "agent", port = port, no_ui = no_ui, "Starting agent development");

    // Kill any existing processes on this port
    kill_port_processes(port).await;
    tokio::time::sleep(Duration::from_millis(500)).await;

    // Build Docker image using utility function
    info!(target: "agent", "Building agent Docker image");
    let mut docker_build = Command::new("docker");
    docker_build
        .arg("build")
        .arg("-t")
        .arg("kepler:dev")
        .arg("-f")
        .arg(project_root.join("Dockerfile"));
    docker_build.current_dir(&project_root);
    docker_build.stdout(Stdio::inherit());
    docker_build.stderr(Stdio::inherit());

    let build_status =
        spawn_and_wait_with_timeout(docker_build, "docker build", get_default_timeout("docker"))
            .await
            .context("Failed to build Docker image")?;

    if !build_status.success() {
        anyhow::bail!("Docker build failed");
    }

    // Run Docker container using utility function
    info!(target: "agent", "Starting agent container");
    let mut docker_run = Command::new("docker");
    docker_run
        .arg("run")
        .arg("--rm")
        .arg("-p")
        .arg(format!("{}:8080", port)) // Map host port to container port 8080
        .arg("-p")
        .arg(format!("{}:8081", port + 1)) // UI port if enabled
        .env("KEPLER_UI_PORT", port.to_string())
        .env("KEPLER_UI_ENABLED", if no_ui { "false" } else { "true" })
        .arg("kepler:dev");
    docker_run.current_dir(&project_root);
    docker_run.stdout(Stdio::inherit());
    docker_run.stderr(Stdio::inherit());

    info!(target: "agent", "Agent container running. Press Ctrl+C to stop.");

    // Use utility function to wait for container - it handles signals and killing
    // Use very long timeout (24 hours) since dev servers run indefinitely
    let timeout = Duration::from_secs(86400); // 24 hours
    match wait_for_process_with_timeout(
        docker_run
            .spawn()
            .context("Failed to start agent container")?,
        "Agent container",
        timeout,
    )
    .await
    {
        Ok(status) => {
            if !status.success() {
                warn!(target: "agent", "Agent container exited with error");
            } else {
                info!(target: "agent", "Agent container exited normally");
            }
        }
        Err(e) => {
            // Process was interrupted or killed - this is expected on Ctrl+C
            if e.to_string().contains("interrupted") || e.to_string().contains("signal") {
                info!(target: "agent", "Agent container stopped by signal");
            } else {
                warn!(target: "agent", error = %e, "Agent container error");
            }
        }
    }

    info!(target: "agent", "Agent dev process stopped");
    Ok(())
}

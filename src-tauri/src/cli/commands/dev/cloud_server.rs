// Cloud server development (sync hub/cloud storage)
use super::common::{find_project_root, kill_port_processes};
use crate::utils::{
    get_default_timeout, spawn_and_wait_with_timeout, wait_for_process_with_timeout,
};
use anyhow::{Context, Result};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use tracing::{info, warn};

/// Start cloud server development - runs the sync hub server
pub async fn start_cloud_server_dev(port: u16) -> Result<()> {
    let project_root = find_project_root()?;

    // Set port environment variables (API-only, no UI)
    std::env::set_var("KEPLER_API_PORT", port.to_string());
    std::env::set_var("KEPLER_UI_ENABLED", "false");

    info!(target: "cloud-server", api_port = port, "Starting cloud server development (API-only)");

    // Kill any existing processes on this port
    kill_port_processes(port).await;
    tokio::time::sleep(Duration::from_millis(500)).await;

    // Build the cloud server binary using utility function
    info!(target: "cloud-server", "Building cloud server");
    let mut cargo_cmd = Command::new("cargo");
    cargo_cmd
        .arg("build")
        .arg("--bin")
        .arg("kepler-cloud-server")
        .arg("--features")
        .arg("cloud-server")
        .arg("--no-default-features");
    cargo_cmd.current_dir(&project_root.join("src-tauri"));
    cargo_cmd.stdout(Stdio::inherit());
    cargo_cmd.stderr(Stdio::inherit());

    let build_status = spawn_and_wait_with_timeout(
        cargo_cmd,
        "cargo build cloud-server",
        get_default_timeout("build"),
    )
    .await
    .context("Failed to build cloud server")?;

    if !build_status.success() {
        anyhow::bail!("Cloud server build failed");
    }

    // Run the cloud server using utility function
    info!(target: "cloud-server", "Starting cloud server");
    let mut server_cmd = Command::new("cargo");
    server_cmd
        .arg("run")
        .arg("--bin")
        .arg("kepler-cloud-server")
        .arg("--features")
        .arg("cloud-server")
        .arg("--no-default-features");
    server_cmd.current_dir(&project_root.join("src-tauri"));
    server_cmd.env("KEPLER_API_PORT", port.to_string());
    server_cmd.env("KEPLER_UI_ENABLED", "false");
    server_cmd.stdout(Stdio::inherit());
    server_cmd.stderr(Stdio::inherit());

    info!(target: "cloud-server", "Cloud server running. Press Ctrl+C to stop.");

    // Use utility function to wait for server - it handles signals and killing
    // Use very long timeout (24 hours) since dev servers run indefinitely
    let timeout = Duration::from_secs(86400); // 24 hours
    match wait_for_process_with_timeout(
        server_cmd.spawn().context("Failed to start cloud server")?,
        "Cloud server",
        timeout,
    )
    .await
    {
        Ok(status) => {
            if !status.success() {
                warn!(target: "cloud-server", "Cloud server exited with error");
            } else {
                info!(target: "cloud-server", "Cloud server exited normally");
            }
        }
        Err(e) => {
            // Process was interrupted or killed - this is expected on Ctrl+C
            if e.to_string().contains("interrupted") || e.to_string().contains("signal") {
                info!(target: "cloud-server", "Cloud server stopped by signal");
            } else {
                warn!(target: "cloud-server", error = %e, "Cloud server error");
            }
        }
    }

    info!(target: "cloud-server", "Cloud server dev process stopped");
    Ok(())
}

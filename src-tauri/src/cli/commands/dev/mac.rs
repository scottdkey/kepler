// macOS app development
use super::common::find_project_root;
use crate::utils::{get_default_timeout, spawn_and_wait_with_timeout};
use anyhow::Result;
use std::process::Stdio;
use tokio::process::Command;
use tracing::info;

/// Start macOS app development - builds and installs, then exits
pub async fn start_mac_dev(port: u16) -> Result<()> {
    let project_root = find_project_root()?;
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };

    // Set port environment variables
    std::env::set_var("VITE_PORT", port.to_string());
    std::env::set_var("TAURI_DEV_PORT", port.to_string());

    info!(target: "mac", port = port, "Building and installing macOS app");

    let mut cmd = Command::new(npm_cmd);
    cmd.arg("run").arg("tauri").arg("dev");
    // For macOS, we can use the default target or specify
    // x86_64-apple-darwin for Intel, aarch64-apple-darwin for Apple Silicon
    #[cfg(target_arch = "x86_64")]
    cmd.arg("--").arg("--target").arg("x86_64-apple-darwin");
    #[cfg(target_arch = "aarch64")]
    cmd.arg("--").arg("--target").arg("aarch64-apple-darwin");
    cmd.env("VITE_PORT", port.to_string());
    cmd.env("TAURI_DEV_PORT", port.to_string());
    cmd.current_dir(&project_root);
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());
    cmd.stdin(Stdio::null());

    // Run the build/install process and wait for it to complete (with timeout and signal handling)
    let status =
        spawn_and_wait_with_timeout(cmd, "npm build mac", get_default_timeout("build")).await?;

    if !status.success() {
        anyhow::bail!("macOS build failed");
    }

    info!(target: "mac", "macOS app built and installed successfully");
    Ok(())
}

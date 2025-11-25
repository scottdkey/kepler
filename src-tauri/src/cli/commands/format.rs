// Format command handler
use super::super::args::FormatTarget;
use super::dev::find_project_root;
use crate::utils::get_default_timeout;
use crate::utils::spawn_and_wait_with_timeout;
use anyhow::{Context, Result};
use std::process::Stdio;
use tokio::process::Command;
use tracing::{info, warn};

/// Handle format command
pub async fn handle_format(target: Option<FormatTarget>, check: bool) -> Result<()> {
    let project_root = find_project_root()?;

    match target {
        Some(FormatTarget::Js) => format_js(&project_root, check).await,
        Some(FormatTarget::Rust) => format_rust(&project_root, check).await,
        None => {
            // Format all
            info!(target: "format", "Formatting all code");
            format_js(&project_root, check).await?;
            format_rust(&project_root, check).await?;
            Ok(())
        }
    }
}

async fn format_js(project_root: &std::path::Path, check: bool) -> Result<()> {
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let mut cmd = Command::new(npm_cmd);

    if check {
        cmd.args(&["run", "format:check"]);
        info!(target: "format", "Checking JavaScript/TypeScript formatting");
    } else {
        cmd.args(&["run", "format"]);
        info!(target: "format", "Formatting JavaScript/TypeScript code");
    }

    cmd.current_dir(project_root);
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());
    cmd.stdin(Stdio::null());

    let status = spawn_and_wait_with_timeout(
        cmd,
        if check {
            "prettier check"
        } else {
            "prettier format"
        },
        get_default_timeout("build"),
    )
    .await
    .context("Failed to run prettier")?;

    if !status.success() {
        if check {
            warn!(target: "format", "JavaScript/TypeScript code is not properly formatted");
            anyhow::bail!("Format check failed");
        } else {
            anyhow::bail!("Formatting failed");
        }
    }

    if check {
        info!(target: "format", "JavaScript/TypeScript code is properly formatted");
    } else {
        info!(target: "format", "JavaScript/TypeScript code formatted successfully");
    }

    Ok(())
}

async fn format_rust(project_root: &std::path::Path, check: bool) -> Result<()> {
    let mut cmd = Command::new("cargo");

    if check {
        cmd.args(&["fmt", "--check"]);
        info!(target: "format", "Checking Rust formatting");
    } else {
        cmd.args(&["fmt"]);
        info!(target: "format", "Formatting Rust code");
    }

    cmd.current_dir(project_root.join("src-tauri"));
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());
    cmd.stdin(Stdio::null());

    let status = spawn_and_wait_with_timeout(
        cmd,
        if check {
            "cargo fmt check"
        } else {
            "cargo fmt"
        },
        get_default_timeout("build"),
    )
    .await
    .context("Failed to run cargo fmt")?;

    if !status.success() {
        if check {
            warn!(target: "format", "Rust code is not properly formatted");
            anyhow::bail!("Format check failed");
        } else {
            anyhow::bail!("Formatting failed");
        }
    }

    if check {
        info!(target: "format", "Rust code is properly formatted");
    } else {
        info!(target: "format", "Rust code formatted successfully");
    }

    Ok(())
}

// Lint command handler
use super::super::args::LintTarget;
use super::dev::find_project_root;
use crate::utils::get_default_timeout;
use crate::utils::spawn_and_wait_with_timeout;
use anyhow::{Context, Result};
use std::process::Stdio;
use tokio::process::Command;
use tracing::{info, warn};

/// Handle lint command
pub async fn handle_lint(target: Option<LintTarget>, fix: bool) -> Result<()> {
    let project_root = find_project_root()?;

    match target {
        Some(LintTarget::Js) => lint_js(&project_root, fix).await,
        Some(LintTarget::Rust) => lint_rust(&project_root, fix).await,
        None => {
            // Lint all
            info!(target: "lint", "Linting all code");
            lint_js(&project_root, fix).await?;
            lint_rust(&project_root, fix).await?;
            Ok(())
        }
    }
}

async fn lint_js(project_root: &std::path::Path, fix: bool) -> Result<()> {
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let mut cmd = Command::new(npm_cmd);

    if fix {
        cmd.args(&["run", "lint:fix"]);
        info!(target: "lint", "Fixing JavaScript/TypeScript linting issues");
    } else {
        cmd.args(&["run", "lint"]);
        info!(target: "lint", "Linting JavaScript/TypeScript code");
    }

    cmd.current_dir(project_root);
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());
    cmd.stdin(Stdio::null());

    let status = spawn_and_wait_with_timeout(
        cmd,
        if fix { "eslint fix" } else { "eslint" },
        get_default_timeout("build"),
    )
    .await
    .context("Failed to run eslint")?;

    if !status.success() {
        if fix {
            warn!(target: "lint", "Some JavaScript/TypeScript linting issues could not be fixed");
        } else {
            warn!(target: "lint", "JavaScript/TypeScript linting found issues");
        }
        anyhow::bail!("Linting failed");
    }

    if fix {
        info!(target: "lint", "JavaScript/TypeScript linting issues fixed");
    } else {
        info!(target: "lint", "JavaScript/TypeScript code passed linting");
    }

    Ok(())
}

async fn lint_rust(project_root: &std::path::Path, fix: bool) -> Result<()> {
    let mut cmd = Command::new("cargo");

    if fix {
        cmd.args(&[
            "clippy",
            "--fix",
            "--allow-dirty",
            "--allow-staged",
            "--",
            "-D",
            "warnings",
        ]);
        info!(target: "lint", "Fixing Rust linting issues");
    } else {
        cmd.args(&["clippy", "--", "-D", "warnings"]);
        info!(target: "lint", "Linting Rust code");
    }

    cmd.current_dir(project_root.join("src-tauri"));
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());
    cmd.stdin(Stdio::null());

    let status = spawn_and_wait_with_timeout(
        cmd,
        if fix {
            "cargo clippy fix"
        } else {
            "cargo clippy"
        },
        get_default_timeout("build"),
    )
    .await
    .context("Failed to run cargo clippy")?;

    if !status.success() {
        if fix {
            warn!(target: "lint", "Some Rust linting issues could not be fixed");
        } else {
            warn!(target: "lint", "Rust linting found issues");
        }
        anyhow::bail!("Linting failed");
    }

    if fix {
        info!(target: "lint", "Rust linting issues fixed");
    } else {
        info!(target: "lint", "Rust code passed linting");
    }

    Ok(())
}

// Common Tauri build utility - provides unified interface for all Tauri builds
use crate::commands::build::utils::{ensure_rust_target, find_project_root};
use crate::utils::{get_default_timeout, spawn_and_wait_with_timeout};
use anyhow::{Context, Result};
use colored::*;
use std::collections::HashMap;
use tokio::process::Command;

/// Tauri build configuration
pub struct TauriBuildConfig {
    /// Target triple (e.g., "x86_64-pc-windows-msvc")
    pub target: String,
    /// Whether to build in release mode
    pub release: bool,
    /// Optional cargo runner (e.g., "cargo-xwin" for Windows cross-compilation)
    pub runner: Option<String>,
    /// Additional environment variables to set
    pub env: HashMap<String, String>,
    /// Additional arguments to pass to cargo tauri build
    pub extra_args: Vec<String>,
}

impl TauriBuildConfig {
    /// Create a new build configuration
    pub fn new(target: impl Into<String>, release: bool) -> Self {
        Self {
            target: target.into(),
            release,
            runner: None,
            env: HashMap::new(),
            extra_args: Vec::new(),
        }
    }
}

/// Build a Tauri app with the given configuration
pub async fn build_tauri_app(config: TauriBuildConfig) -> Result<()> {
    let project_root = find_project_root()?;
    let tauri_dir = project_root.join("src-tauri");

    // Generate icons from SVG before building
    crate::commands::build::utils::generate_icons(&project_root).await?;

    // Ensure the target is installed
    if !config.target.is_empty() {
        ensure_rust_target(&config.target).await?;
    }

    // Set environment variables in current process FIRST
    // This ensures they're available to any child processes (cargo-xwin -> cargo -> build scripts)
    for (key, value) in &config.env {
        std::env::set_var(key, value);
    }

    // For Windows cross-compilation with cargo-xwin, we need to ensure environment variables
    // are available to build scripts. If we have a runner and environment variables,
    // create a wrapper script to ensure they're exported.
    let use_wrapper = config.runner.is_some() && !config.env.is_empty();
    let mut cmd = if use_wrapper {
        // Create a wrapper script that exports all environment variables
        let mut script = String::from("#!/bin/sh\nset -e\n");

        // Export all environment variables
        // CRITICAL: These must be exported before cargo runs so build scripts can see them
        // cc-rs (used by ring and libsqlite3-sys) reads these environment variables
        // The order matters: cc-rs checks CC_x86_64-pc-windows-msvc first, then CC_x86_64_pc_windows_msvc, then TARGET_CC, then CC
        for (key, value) in &config.env {
            // Escape special characters in values
            // Handle spaces and special shell characters properly
            let escaped_value = value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('$', "\\$")
                .replace('`', "\\`");
            script.push_str(&format!("export {}=\"{}\"\n", key, escaped_value));
        }

        // Debug: Verify environment variables are set (only if KEPLER_DEBUG is set)
        script.push_str("if [ -n \"$KEPLER_DEBUG\" ]; then\n");
        script.push_str("  echo 'Environment variables for build scripts:'\n");
        for (key, _) in &config.env {
            if key.starts_with("CC") || key.starts_with("CFLAGS") {
                script.push_str(&format!("  echo '  {}='\"${}\"\n", key, key));
            }
        }
        script.push_str("fi\n");

        // Build the cargo tauri command
        // NOTE: Don't use 'exec' - we want the environment variables to persist
        // through the entire build process, including when cargo-xwin spawns cargo
        // Also, we need to ensure the environment variables are available to all child processes
        script.push_str("cd \"");
        script.push_str(&tauri_dir.to_string_lossy());
        script.push_str("\"\n");
        // CRITICAL: Re-export ALL environment variables before running cargo
        // This ensures they're available to cargo-xwin and all child processes
        // cc-rs checks these in order: CC_x86_64-pc-windows-msvc, CC_x86_64_pc_windows_msvc, TARGET_CC, CC
        for (key, value) in &config.env {
            let escaped_value = value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('$', "\\$")
                .replace('`', "\\`");
            script.push_str(&format!("export {}=\"{}\"\n", key, escaped_value));
        }

        // Verify critical environment variables are set (fail fast if not)
        script.push_str("if [ -z \"$CC_x86_64-pc-windows-msvc\" ] && [ -z \"$CC_x86_64_pc_windows_msvc\" ] && [ -z \"$TARGET_CC\" ]; then\n");
        script.push_str("  echo 'ERROR: CC environment variables not set!' >&2\n");
        script
            .push_str("  echo '  CC_x86_64-pc-windows-msvc='\"$CC_x86_64-pc-windows-msvc\" >&2\n");
        script
            .push_str("  echo '  CC_x86_64_pc_windows_msvc='\"$CC_x86_64_pc_windows_msvc\" >&2\n");
        script.push_str("  echo '  TARGET_CC='\"$TARGET_CC\" >&2\n");
        script.push_str("  exit 1\n");
        script.push_str("fi\n");

        // Run npx tauri build with environment variables explicitly set
        // This ensures they're available to cargo-xwin and all child processes
        // Note: tauri build builds in release mode by default
        script.push_str("npx tauri build");

        // tauri build is release by default, only add --debug for debug builds
        if !config.release {
            script.push_str(" --debug");
        }

        if !config.target.is_empty() {
            script.push_str(" --target ");
            script.push_str(&config.target);
        }

        if let Some(runner) = &config.runner {
            script.push_str(" --runner ");
            script.push_str(runner);
        }

        for arg in &config.extra_args {
            script.push_str(" ");
            script.push_str(arg);
        }
        script.push('\n');

        // Write wrapper script to temp file
        let wrapper_path = std::env::temp_dir().join("kepler-tauri-build-wrapper.sh");
        std::fs::write(&wrapper_path, script).context("Failed to write build wrapper script")?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&wrapper_path, std::fs::Permissions::from_mode(0o755))
                .context("Failed to make wrapper script executable")?;
        }

        // Print wrapper script path for debugging
        println!(
            "{}",
            format!("Using build wrapper script: {}", wrapper_path.display()).cyan()
        );

        // If KEPLER_DEBUG is set, print the wrapper script contents
        if std::env::var("KEPLER_DEBUG").is_ok() {
            let script_content = std::fs::read_to_string(&wrapper_path)
                .unwrap_or_else(|_| "Could not read wrapper script".to_string());
            println!(
                "{}",
                format!("Wrapper script contents:\n{}", script_content).cyan()
            );
        }

        let mut cmd = Command::new("sh");
        cmd.arg(wrapper_path.to_string_lossy().as_ref());

        // CRITICAL: Also set environment variables on the Command itself
        // This ensures they're available even if cargo-xwin spawns processes that don't inherit from shell
        // cc-rs checks these in order: CC_x86_64-pc-windows-msvc, CC_x86_64_pc_windows_msvc, TARGET_CC, CC
        for (key, value) in &config.env {
            cmd.env(key, value);
        }

        // Set working directory
        cmd.current_dir(&tauri_dir);

        cmd
    } else {
        // Use npx tauri build (not cargo tauri build)
        // Note: tauri build builds in release mode by default
        // Use --debug flag for debug builds
        let npm_cmd = if cfg!(windows) { "npx.cmd" } else { "npx" };
        let mut cmd = Command::new(npm_cmd);
        cmd.arg("tauri").arg("build");

        // tauri build is release by default, only add --debug for debug builds
        if !config.release {
            cmd.arg("--debug");
        }

        // Set target only if specified (empty target means build for current platform)
        if !config.target.is_empty() {
            cmd.arg("--target").arg(&config.target);
        }

        // Set runner if specified
        if let Some(runner) = &config.runner {
            cmd.arg("--runner").arg(runner);
        }

        // Add extra arguments
        for arg in &config.extra_args {
            cmd.arg(arg);
        }

        // Set working directory to project root (not tauri_dir) for npm commands
        cmd.current_dir(&project_root);

        // Also explicitly set environment variables for the command
        for (key, value) in &config.env {
            cmd.env(key, value);
        }

        cmd
    };

    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());

    let target_desc = if config.target.is_empty() {
        "current platform".to_string()
    } else {
        config.target.clone()
    };

    let command_desc = if use_wrapper {
        format!("npx tauri build --target {} (via wrapper)", target_desc)
    } else {
        format!("npx tauri build --target {}", target_desc)
    };

    let status =
        spawn_and_wait_with_timeout(cmd, &command_desc, get_default_timeout("build")).await?;

    if !status.success() {
        anyhow::bail!("Tauri build failed for target: {}", target_desc);
    }

    Ok(())
}

/// Build configuration presets for different platforms
impl TauriBuildConfig {
    /// Windows build configuration (native)
    #[cfg(target_os = "windows")]
    pub fn windows_native(release: bool) -> Self {
        Self::new("x86_64-pc-windows-msvc", release)
    }

    /// macOS build configuration
    /// For Apple Silicon Macs, use aarch64-apple-darwin; for Intel, use x86_64-apple-darwin
    pub fn macos(release: bool) -> Self {
        // Build for current architecture by default (empty target)
        // Tauri will build for the current platform automatically
        // Only build the app bundle, skip DMG (which requires additional setup)
        Self {
            target: String::new(), // Empty target = current platform
            release,
            runner: None,
            env: HashMap::new(),
            extra_args: vec!["--bundles".to_string(), "app".to_string()], // Only build app bundle, skip DMG
        }
    }

    /// Linux build configuration
    pub fn linux(release: bool) -> Self {
        Self::new("x86_64-unknown-linux-gnu", release)
    }

    /// Build all platforms (no specific target)
    pub fn all(release: bool) -> Self {
        // For "all", we don't specify a target - Tauri will build for the current platform
        Self {
            target: String::new(), // Empty target means build for current platform
            release,
            runner: None,
            env: HashMap::new(),
            extra_args: Vec::new(),
        }
    }
}

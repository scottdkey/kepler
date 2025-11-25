use crate::utils::{binaries::CLI_BINARY_NAME, get_default_timeout, spawn_and_wait_with_timeout};
use anyhow::{Context, Result};
use colored::*;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const INSTALL_MARKER: &str = "# Added by kepler install";

pub async fn install() -> Result<()> {
    println!("{}", "Installing kepler CLI globally...".green());
    println!();

    // Get the current binary path
    let current_exe = env::current_exe().context("Failed to get current executable path")?;

    // Determine install directory
    let install_dir = env::var("INSTALL_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            env::var("HOME")
                .map(|h| PathBuf::from(h).join("bin"))
                .unwrap_or_else(|_| PathBuf::from("/usr/local/bin"))
        });

    // Create install directory
    fs::create_dir_all(&install_dir).context(format!(
        "Failed to create install directory: {:?}",
        install_dir
    ))?;

    let target_binary = install_dir.join(CLI_BINARY_NAME);

    // Copy current binary to install location
    println!(
        "{}",
        format!("Copying binary to {}...", target_binary.display()).yellow()
    );
    fs::copy(&current_exe, &target_binary)
        .context(format!("Failed to copy binary to {:?}", target_binary))?;

    // Make executable
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&target_binary)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&target_binary, perms)?;
    }

    println!(
        "{}",
        format!("✓ Binary installed to {}", target_binary.display()).green()
    );

    // Configure PATH
    configure_path(&install_dir)?;

    println!();
    println!(
        "{}",
        format!("✓ Installed kepler to {}", install_dir.display()).green()
    );
    println!();
    println!("Usage:");
    println!("  kepler install kepler willow  # Install kepler to willow server");
    println!("  kepler deploy portainer  # Deploy portainer (uses PORTAINER_SERVER from env)");
    println!("  kepler deploy traefik  # Deploy traefik (uses TRAEFIK_SERVER from env)");
    println!("  kepler install envs  # Sync env.example to 1Password");
    println!("  kepler update envs  # Update envs from env.example");
    println!("  kepler uninstall envs  # Remove unused envs from 1Password");
    println!("  kepler setup cloudflare  # Setup Cloudflare API token");
    println!("  kepler setup tailscale  # Setup Tailscale API token");
    println!("  kepler setup portainer  # Setup Portainer API key");
    println!("  kepler test  # Test connectivity to servers");
    println!("  kepler gen <server>  # Generate types from GraphQL schema");
    println!();
    println!(
        "{}",
        "⚠ If kepler is not found, run: source ~/.zshrc (or restart your terminal)".yellow()
    );

    Ok(())
}

/// Build kepler CLI from source
pub async fn build_kepler() -> Result<()> {
    build_kepler_with_profile(false).await
}

/// Build kepler CLI from source with optional dev profile (faster for development)
pub async fn build_kepler_with_profile(use_dev: bool) -> Result<()> {
    let profile = if use_dev { "dev" } else { "release" };
    println!(
        "{}",
        format!("Building kepler CLI ({})...", profile).green()
    );
    println!();

    // Find project root (src-tauri directory)
    let project_root = find_project_root()?;
    let kepler_dir = project_root.join("src-tauri");

    if !kepler_dir.exists() {
        anyhow::bail!("Could not find src-tauri directory. Are you in the project root?");
    }

    // Run cargo build with appropriate profile (async to allow cancellation)
    use tokio::process::Command as TokioCommand;

    let mut cmd = TokioCommand::new("cargo");
    cmd.arg("build");
    if !use_dev {
        cmd.arg("--release");
    }
    cmd.arg("--bin");
    cmd.arg(CLI_BINARY_NAME);
    cmd.arg("--features");
    cmd.arg("cli");
    cmd.arg("--no-default-features");
    cmd.current_dir(&kepler_dir);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());
    cmd.stdin(std::process::Stdio::null());

    // Spawn and wait with timeout and signal handling (allows cancellation with Ctrl+C)
    let status =
        spawn_and_wait_with_timeout(cmd, "cargo build", get_default_timeout("build")).await?;

    if !status.success() {
        anyhow::bail!("Build failed");
    }

    println!();
    println!("{}", "✓ Build successful".green());

    Ok(())
}

/// Build and install kepler CLI
pub async fn build_and_install() -> Result<()> {
    build_and_install_with_profile(false).await
}

/// Build and install kepler CLI with optional dev profile (faster for development)
pub async fn build_and_install_with_profile(use_dev: bool) -> Result<()> {
    build_kepler_with_profile(use_dev).await?;
    println!();

    // Get the built binary path
    let project_root = find_project_root()?;
    let profile_dir = if use_dev { "debug" } else { "release" };
    let built_binary = project_root
        .join("src-tauri")
        .join("target")
        .join(profile_dir)
        .join(CLI_BINARY_NAME);

    if !built_binary.exists() {
        anyhow::bail!("Built binary not found at: {:?}", built_binary);
    }

    // Determine install directory
    let install_dir = env::var("INSTALL_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            env::var("HOME")
                .map(|h| PathBuf::from(h).join("bin"))
                .unwrap_or_else(|_| PathBuf::from("/usr/local/bin"))
        });

    // Create install directory
    fs::create_dir_all(&install_dir).context(format!(
        "Failed to create install directory: {:?}",
        install_dir
    ))?;

    let target_binary = install_dir.join(CLI_BINARY_NAME);

    // ALWAYS install - remove old binary first to ensure fresh copy
    if target_binary.exists() {
        fs::remove_file(&target_binary)
            .context(format!("Failed to remove old binary: {:?}", target_binary))?;
    }

        // Copy built binary to install location
        println!(
            "{}",
            format!("Installing to {}...", target_binary.display()).yellow()
        );
        fs::copy(&built_binary, &target_binary)
            .context(format!("Failed to copy binary to {:?}", target_binary))?;

        // Make executable
        #[cfg(unix)]
        {
        use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&target_binary)?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&target_binary, perms)?;
        }

        println!(
            "{}",
            format!("✓ Binary installed to {}", target_binary.display()).green()
        );

    // Configure PATH - ensure it's prepended BEFORE .cargo/bin
    configure_path(&install_dir)?;

        println!();
        println!(
            "{}",
            format!("✓ Installed kepler to {}", install_dir.display()).green()
        );
    Ok(())
}

fn find_project_root() -> Result<PathBuf> {
    let mut current = env::current_dir()?;

    loop {
        // Look for project root indicators
        // Check for src-tauri directory (current structure)
        if current.join("src-tauri").exists()
            && current.join("src-tauri").join("Cargo.toml").exists()
        {
            return Ok(current);
        }
        // Check for old monorepo structure (backward compatibility)
        if current.join("packages").exists() && current.join("packages").join("kepler").exists() {
            return Ok(current);
        }
        // Check for compose-files directory (another indicator)
        if current.join("compose-files").exists() && current.join("src-tauri").exists() {
            return Ok(current);
        }

        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }

    anyhow::bail!("Could not find project root. Please run from the homelab project directory.");
}

pub async fn uninstall() -> Result<()> {
    println!("{}", "Uninstalling kepler CLI...".yellow());
    println!();

    // Determine install directory
    let install_dir = env::var("INSTALL_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            env::var("HOME")
                .map(|h| PathBuf::from(h).join("bin"))
                .unwrap_or_else(|_| PathBuf::from("/usr/local/bin"))
        });

    let target_binary = install_dir.join(CLI_BINARY_NAME);

    // Remove binary from install directory
    if target_binary.exists() {
        fs::remove_file(&target_binary)
            .context(format!("Failed to remove binary: {:?}", target_binary))?;
        println!(
            "{}",
            format!("✓ Removed binary from {}", target_binary.display()).green()
        );
    } else {
        println!(
            "{}",
            format!("⚠ Binary not found at {}", target_binary.display()).yellow()
        );
    }

    // Also check and remove from .cargo/bin if it exists (from cargo install)
    let cargo_bin = env::var("HOME")
        .map(|h| {
            PathBuf::from(h)
                .join(".cargo")
                .join("bin")
                .join(CLI_BINARY_NAME)
        })
        .ok();
    if let Some(ref cargo_binary) = cargo_bin {
        if cargo_binary.exists() {
            println!(
                "{}",
                "Found kepler binary in ~/.cargo/bin (from cargo install)".yellow()
            );
            println!("{}", "  Note: This binary was installed via 'cargo install' and will not be removed automatically.".cyan());
            println!("{}", "  To remove it, run: cargo uninstall kepler".cyan());
        }
    }

    // Remove PATH entries from all shell config files
    remove_path_entry(&install_dir)?;

    // Also remove from .zshenv if it exists
    let home = env::var("HOME").context("HOME environment variable not set")?;
    let zshenv = PathBuf::from(&home).join(".zshenv");
    if zshenv.exists() {
        remove_path_entry_from_file(&zshenv, &install_dir)?;
    }

    println!();
    println!("{}", "✓ Uninstalled kepler".green());
    println!(
        "{}",
        "  Removed binary and PATH entries from shell config files".green()
    );

    Ok(())
}

fn configure_path(install_dir: &Path) -> Result<()> {
    println!();
    println!("{}", "Configuring PATH...".yellow());

    // CRITICAL: Configure .zshenv FIRST (loaded before .zshrc and .cargo/env)
    // This ensures ~/bin comes BEFORE .cargo/bin in PATH
    let home = env::var("HOME").context("HOME environment variable not set")?;
    let zshenv = PathBuf::from(&home).join(".zshenv");

    if zshenv.exists() {
        configure_path_in_file(&zshenv, install_dir, true)?;
    }

    // Also configure .zshrc (fallback)
    let shell_config = find_shell_config()?;

    if let Some(ref config_path) = shell_config {
        let config_content = fs::read_to_string(config_path)
            .context(format!("Failed to read shell config: {:?}", config_path))?;

        // Check if already configured
        if config_content.contains(INSTALL_MARKER) {
            println!(
                "{}",
                format!("✓ {} already configured", config_path.display()).green()
            );
            if !is_in_path(install_dir) {
                println!(
                    "{}",
                    format!(
                        "⚠ PATH not loaded in current session - run: source {}",
                        config_path.display()
                    )
                    .yellow()
                );
            }
            return Ok(());
        }

        // Add PATH entry
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(config_path)
            .context(format!("Failed to open shell config: {:?}", config_path))?;

        writeln!(file)?;
        writeln!(file, "{}", INSTALL_MARKER)?;
        // Prepend to PATH so it takes precedence over other locations (e.g., .cargo/bin)
        // Use $PATH for proper shell variable expansion
        writeln!(file, "export PATH=\"{}$PATH\"", install_dir.display())?;

        println!(
            "{}",
            format!(
                "✓ Added {} to PATH in {}",
                install_dir.display(),
                config_path.display()
            )
            .green()
        );
    } else {
        println!("{}", "⚠ Could not find ~/.zshrc or ~/.bashrc".yellow());
        println!("{}", "  Please manually add to your shell config:".yellow());
        println!(
            "{}",
            format!("    export PATH=\"{}$PATH\"", install_dir.display())
        );
    }

    println!();
    println!("{}", "⚠ IMPORTANT: Restart your terminal or run:".yellow());
    println!("{}", "  source ~/.zshenv && source ~/.zshrc".yellow());
    println!("{}", "  Then verify: which kepler".yellow());

    Ok(())
}

fn configure_path_in_file(
    config_path: &Path,
    install_dir: &Path,
    prepend_before_cargo: bool,
) -> Result<()> {
    let config_content = fs::read_to_string(config_path)
        .context(format!("Failed to read shell config: {:?}", config_path))?;

    // Check if already configured
    if config_content.contains(INSTALL_MARKER) {
        println!(
            "{}",
            format!("✓ {} already configured", config_path.display()).green()
        );
        return Ok(());
    }

    // If we need to prepend before .cargo/env, find where it's sourced and insert before it
    let lines: Vec<&str> = config_content.lines().collect();
    let mut new_lines = Vec::new();
    let install_dir_str = install_dir.to_string_lossy().to_string();
    let mut inserted = false;

    for line in lines.iter() {
        // If we need to insert after .cargo/env and we found it
        if prepend_before_cargo
            && (line.contains(".cargo/env") || line.contains("cargo/env"))
            && !inserted
        {
            // Insert kepler PATH entry AFTER .cargo/env is sourced
            // This ensures our bin comes FIRST (we prepend after cargo prepends)
            new_lines.push(line.to_string());
            new_lines.push("".to_string());
            new_lines.push(format!("# {}", INSTALL_MARKER));
            // Use $PATH (not PATH) for proper shell variable expansion
            new_lines.push(format!("export PATH=\"{}$PATH\"", install_dir_str));
            inserted = true;
        } else {
            new_lines.push(line.to_string());
        }
    }

    // If we didn't find .cargo/env, append at the end
    if !inserted {
        new_lines.push("".to_string());
        new_lines.push(format!("# {}", INSTALL_MARKER));
        // Use $PATH (not PATH) for proper shell variable expansion
        new_lines.push(format!("export PATH=\"{}$PATH\"", install_dir_str));
    }

    let new_content = new_lines.join("\n");
    fs::write(config_path, new_content)
        .context(format!("Failed to write shell config: {:?}", config_path))?;

    println!(
        "{}",
        format!(
            "✓ Added {} to PATH in {} (after .cargo/env, ensuring it comes first)",
            install_dir.display(),
            config_path.display()
        )
        .green()
    );

    Ok(())
}

fn remove_path_entry(install_dir: &Path) -> Result<()> {
    let shell_config = find_shell_config()?;

    if let Some(ref config_path) = shell_config {
        remove_path_entry_from_file(config_path, install_dir)?;
    }

    Ok(())
}

fn remove_path_entry_from_file(config_path: &Path, install_dir: &Path) -> Result<()> {
    if !config_path.exists() {
        return Ok(());
    }

        let config_content = fs::read_to_string(config_path)
            .context(format!("Failed to read shell config: {:?}", config_path))?;

    let install_dir_str = install_dir.to_string_lossy().to_string();
    let has_marker = config_content.contains(INSTALL_MARKER);
    let has_path_entry = config_content.contains(&install_dir_str);

    if !has_marker && !has_path_entry {
            return Ok(());
        }

    // Remove the marker line and the PATH export line(s)
        let lines: Vec<&str> = config_content.lines().collect();
        let mut new_lines = Vec::new();
        let mut skip_next = false;

        for line in lines {
        // Skip the marker line
            if line.contains(INSTALL_MARKER) {
                skip_next = true;
                continue;
            }
        // Skip PATH export lines that contain the install directory (after marker or standalone)
        if (skip_next || !has_marker)
                && line.contains("export PATH")
            && line.contains(&install_dir_str)
            {
                skip_next = false;
                continue;
            }
            skip_next = false;
            new_lines.push(line);
        }

        let new_content = new_lines.join("\n");
        fs::write(config_path, new_content)
            .context(format!("Failed to write shell config: {:?}", config_path))?;

        println!(
            "{}",
            format!("✓ Removed PATH entry from {}", config_path.display()).green()
        );

    Ok(())
}

fn find_shell_config() -> Result<Option<PathBuf>> {
    let home = env::var("HOME").context("HOME environment variable not set")?;
    let home_path = PathBuf::from(home);

    // Try .zshrc first (macOS default)
    let zshrc = home_path.join(".zshrc");
    if zshrc.exists() {
        return Ok(Some(zshrc));
    }

    // Fall back to .bashrc
    let bashrc = home_path.join(".bashrc");
    if bashrc.exists() {
        return Ok(Some(bashrc));
    }

    Ok(None)
}

fn is_in_path(dir: &Path) -> bool {
    env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .any(|p| Path::new(p) == dir)
}

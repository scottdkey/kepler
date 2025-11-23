use anyhow::{Context, Result};
use colored::*;
use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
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

    let target_binary = install_dir.join("kepler");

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
    cmd.arg("kepler");
    cmd.arg("--features");
    cmd.arg("cli");
    cmd.arg("--no-default-features");
    cmd.current_dir(&kepler_dir);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());
    cmd.stdin(std::process::Stdio::null());
    // CRITICAL: Stay in same process group - no exceptions
    #[cfg(unix)]
    {
        unsafe {
            cmd.pre_exec(|| Ok(())); // Explicitly stay in same process group
        }
    }

    // Spawn the process and wait for it (allows cancellation with Ctrl+C)
    let mut child = cmd
        .spawn()
        .context("Failed to run cargo build. Is Rust/Cargo installed?")?;

    // Wait for the process to complete, but allow cancellation
    let status = tokio::select! {
        result = child.wait() => {
            result.context("Failed to wait for cargo build process")?
        }
        _ = tokio::signal::ctrl_c() => {
            // Ctrl+C pressed - kill the cargo process
            let _ = child.kill().await;
            anyhow::bail!("Build cancelled by user");
        }
    };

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
        .join("kepler");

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

    let target_binary = install_dir.join("kepler");

    // Check if binary changed before reinstalling
    let should_install = if target_binary.exists() {
        let built_meta = fs::metadata(&built_binary)?;
        let target_meta = fs::metadata(&target_binary)?;

        // Compare modification times
        let built_mtime = built_meta.modified()?;
        let target_mtime = target_meta.modified()?;

        built_mtime > target_mtime || built_meta.len() != target_meta.len()
    } else {
        true
    };

    if should_install {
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
            let mut perms = fs::metadata(&target_binary)?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&target_binary, perms)?;
        }

        println!(
            "{}",
            format!("✓ Binary installed to {}", target_binary.display()).green()
        );
    } else {
        println!(
            "{}",
            format!("✓ Binary unchanged, skipping install").green()
        );
    }

    // Configure PATH (only needed once, but harmless to call multiple times)
    configure_path(&install_dir)?;

    if should_install {
        println!();
        println!(
            "{}",
            format!("✓ Installed kepler to {}", install_dir.display()).green()
        );
    }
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

    let target_binary = install_dir.join("kepler");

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

    // Remove PATH entry
    remove_path_entry(&install_dir)?;

    println!();
    println!("{}", "✓ Uninstalled kepler".green());

    Ok(())
}

fn configure_path(install_dir: &Path) -> Result<()> {
    println!();
    println!("{}", "Configuring PATH...".yellow());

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
        writeln!(file, "export PATH=\"$PATH:{}\"", install_dir.display())?;

        println!(
            "{}",
            format!(
                "✓ Added {} to PATH in {}",
                install_dir.display(),
                config_path.display()
            )
            .green()
        );
        println!();
        println!(
            "{}",
            format!("⚠ Please run: source {}", config_path.display()).yellow()
        );
        println!(
            "{}",
            "  Or restart your terminal to use 'kepler' command".yellow()
        );
    } else {
        println!("{}", "⚠ Could not find ~/.zshrc or ~/.bashrc".yellow());
        println!("{}", "  Please manually add to your shell config:".yellow());
        println!(
            "{}",
            format!("    export PATH=\"$PATH:{}\"", install_dir.display())
        );
    }

    Ok(())
}

fn remove_path_entry(install_dir: &Path) -> Result<()> {
    let shell_config = find_shell_config()?;

    if let Some(ref config_path) = shell_config {
        let config_content = fs::read_to_string(config_path)
            .context(format!("Failed to read shell config: {:?}", config_path))?;

        if !config_content.contains(INSTALL_MARKER) {
            println!(
                "{}",
                format!(
                    "  (No PATH entry added by kepler found in {})",
                    config_path.display()
                )
                .yellow()
            );
            return Ok(());
        }

        // Remove the marker line and the PATH export line
        let lines: Vec<&str> = config_content.lines().collect();
        let mut new_lines = Vec::new();
        let mut skip_next = false;

        for line in lines {
            if line.contains(INSTALL_MARKER) {
                skip_next = true;
                continue;
            }
            if skip_next
                && line.contains("export PATH")
                && line.contains(&install_dir.to_string_lossy().to_string())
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
        println!(
            "{}",
            format!("⚠ Please run: source {}", config_path.display()).yellow()
        );
        println!(
            "{}",
            "  Or restart your terminal for changes to take effect".yellow()
        );
    }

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

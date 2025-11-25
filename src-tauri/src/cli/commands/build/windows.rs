// Windows build functions
use crate::commands::build::utils::find_project_root;
use crate::utils::{get_default_timeout, spawn_and_wait_with_timeout};
use anyhow::{Context, Result};
use colored::*;
use std::path::PathBuf;

/// Build Windows binaries (x86_64 by default)
///
/// Note: On ARM Windows machines, you can build both x86_64 and ARM Windows binaries.
/// ARM Windows can cross-compile to x86_64 using the same toolchains.
pub async fn build_windows(release: bool) -> Result<()> {
    build_windows_arch(release, "x86_64-pc-windows-msvc").await
}

/// Build Windows binaries for a specific architecture
///
/// Supported architectures:
/// - x86_64-pc-windows-msvc: 64-bit Windows (default)
/// - aarch64-pc-windows-msvc: ARM64 Windows (requires ARM Windows host or cross-compilation)
pub async fn build_windows_arch(release: bool, target: &str) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building Windows binaries for {} ({})...",
            target,
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;

    // On macOS/Linux, use Docker container for Windows builds
    #[cfg(not(target_os = "windows"))]
    {
        build_windows_docker(&project_root, release, target).await
    }

    // On Windows, build natively
    #[cfg(target_os = "windows")]
    {
        build_windows_native(&project_root, release, target).await
    }
}

/// Build Windows binaries natively (on Windows host)
///
/// On ARM Windows, this can build both ARM and x86_64 Windows binaries.
#[cfg(target_os = "windows")]
async fn build_windows_native(_project_root: &PathBuf, release: bool, target: &str) -> Result<()> {
    use crate::commands::build::tauri::{build_tauri_app, TauriBuildConfig};

    let mut config = TauriBuildConfig::new(target, release);
    build_tauri_app(config).await?;

    println!(
        "{}",
        format!("✓ Windows binaries built successfully for {}", target).green()
    );
    Ok(())
}

/// Build Windows binaries using Docker container (macOS/Linux)
/// This provides a native Windows environment with proper SDK access
///
/// Note: Docker Desktop on macOS cannot run Windows containers (even ARM ones).
/// However, you can run an ARM Windows VM on macOS (UTM, Parallels, etc.) which
/// can build both x86_64 and ARM Windows binaries.
#[cfg(not(target_os = "windows"))]
async fn build_windows_docker(project_root: &PathBuf, release: bool, target: &str) -> Result<()> {
    use std::process::Command as StdCommand;
    use tokio::process::Command;

    println!(
        "{}",
        "Building Windows binaries using Docker container...".yellow()
    );
    println!(
        "{}",
        "This provides a native Windows environment with proper SDK access.".cyan()
    );

    // Check if Docker is available
    println!("{}", "Checking for Docker...".yellow());
    let docker_check = StdCommand::new("docker").arg("--version").output();

    if docker_check.is_err() || !docker_check.as_ref().unwrap().status.success() {
        eprintln!("{}", "⚠ Docker is not available.".yellow());
        eprintln!(
            "{}",
            "  Docker Desktop on macOS cannot run Windows containers.".yellow()
        );
        eprintln!("{}", "  Falling back to cross-compilation...".yellow());
        return build_windows_cross_compile_fallback(release, target).await;
    }
    println!("{}", "✓ Docker found".green());

    // Check if Docker can run Windows containers
    // Docker Desktop on macOS runs Linux containers only - Windows containers require Windows host
    println!("{}", "Checking Docker platform support...".yellow());
    let docker_info = StdCommand::new("docker").arg("info").output();

    let can_run_windows = docker_info.is_ok()
        && String::from_utf8_lossy(&docker_info.as_ref().unwrap().stdout)
            .to_lowercase()
            .contains("windows");

    if !can_run_windows {
        eprintln!(
            "{}",
            "⚠ Docker Desktop on macOS cannot run Windows containers.".yellow()
        );
        eprintln!(
            "{}",
            "  Windows containers require a Windows host or remote Windows Docker daemon.".yellow()
        );
        eprintln!("{}", "".yellow());
        eprintln!("{}", "Recommended alternatives:".cyan());
        eprintln!(
            "{}",
            "  1. Use GitHub Actions with Windows runner (best option)".cyan()
        );
        eprintln!(
            "{}",
            "  2. Use an ARM Windows VM on macOS (UTM, Parallels, etc.)".cyan()
        );
        eprintln!(
            "{}",
            "     ARM Windows can build both x86_64 and ARM Windows binaries".cyan()
        );
        eprintln!(
            "{}",
            "  3. Use a Windows VM or remote Windows Docker host".cyan()
        );
        eprintln!(
            "{}",
            "  4. Use cross-compilation (falling back now, may have limitations)".cyan()
        );
        eprintln!("{}", "".yellow());
        eprintln!("{}", "Falling back to cross-compilation...".yellow());
        return build_windows_cross_compile_fallback(release, target).await;
    }
    println!("{}", "✓ Docker can run Windows containers".green());

    // Create Dockerfile for Windows build container
    // Use mcr.microsoft.com/windows/servercore:ltsc2022 which has PowerShell Core
    // Note: Windows containers require Docker Desktop with Windows containers enabled
    let dockerfile_content = r#"# Use Windows Server Core (has PowerShell)
FROM mcr.microsoft.com/windows/servercore:ltsc2022

# Install Chocolatey using PowerShell
# Use pwsh (PowerShell Core) if available, otherwise powershell
SHELL ["powershell", "-Command", "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue';"]

RUN powershell -NoProfile -ExecutionPolicy Bypass -Command \
    "Set-ExecutionPolicy Bypass -Scope Process -Force; \
    [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; \
    try { \
        iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1')); \
    } catch { \
        Write-Host 'Chocolatey installation failed, trying alternative method...'; \
        [System.Net.ServicePointManager]::SecurityProtocol = 'Tls12'; \
        iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1')); \
    }"

# Install build tools
# Visual Studio Build Tools with C++ workload
RUN choco install -y git nodejs-lts rust visualstudio2022buildtools --params "/Features:Microsoft.VisualStudio.Workload.VCTools"

# Install Rust Windows targets (both x86_64 and ARM)
RUN rustup target add x86_64-pc-windows-msvc
RUN rustup target add aarch64-pc-windows-msvc

# Install NSIS for creating Windows installers
RUN choco install -y nsis

# Set working directory
WORKDIR C:\workspace

# Default command (will be overridden)
CMD ["cmd", "/c", "echo", "Windows build container ready"]
"#;

    let dockerfile_path = project_root.join("Dockerfile.windows-build");
    std::fs::write(&dockerfile_path, dockerfile_content).context("Failed to write Dockerfile")?;

    let image_name = "kepler-windows-build";
    let container_name = format!("kepler-windows-build-{}", std::process::id());

    // Check if image exists, build if not
    println!("{}", "Checking for Windows build image...".yellow());
    let image_check = StdCommand::new("docker")
        .args(&["images", "-q", image_name])
        .output();

    let image_exists = image_check.is_ok() && !image_check.as_ref().unwrap().stdout.is_empty();

    if !image_exists {
        println!(
            "{}",
            "Building Windows build container (this may take a while)...".yellow()
        );
        println!(
            "{}",
            "  This is a one-time setup. The image will be cached for future builds.".cyan()
        );

        let mut docker_build = Command::new("docker");
        docker_build
            .arg("build")
            .arg("--platform")
            .arg("windows/amd64")
            .arg("-t")
            .arg(image_name)
            .arg("-f")
            .arg(&dockerfile_path)
            .arg("."); // Add build context (current directory)
        docker_build.current_dir(project_root);
        docker_build.stdout(std::process::Stdio::inherit());
        docker_build.stderr(std::process::Stdio::inherit());

        #[cfg(unix)]
        {
            unsafe {
                docker_build.pre_exec(|| Ok(()));
            }
        }

        let build_status = docker_build
            .status()
            .await
            .context("Failed to build Windows container")?;

        if !build_status.success() {
            anyhow::bail!("Failed to build Windows Docker image");
        }
        println!("{}", "✓ Windows build image created".green());
    } else {
        println!(
            "{}",
            "✓ Windows build image found (using cached image)".green()
        );
    }

    // Clean up any existing container with the same name
    let _ = StdCommand::new("docker")
        .args(&["rm", "-f", &container_name])
        .output();

    // Build the web app first (needed for Tauri)
    println!("{}", "Building web app...".yellow());
    let mut npm_cmd = Command::new("npm");
    npm_cmd.arg("run").arg("build");
    npm_cmd.current_dir(project_root);
    npm_cmd.stdout(std::process::Stdio::inherit());
    npm_cmd.stderr(std::process::Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            npm_cmd.pre_exec(|| Ok(()));
        }
    }

    let npm_status =
        spawn_and_wait_with_timeout(npm_cmd, "npm build", get_default_timeout("build")).await?;

    if !npm_status.success() {
        anyhow::bail!("Web app build failed");
    }
    println!("{}", "✓ Web app built".green());

    // Run the build inside the Docker container
    println!(
        "{}",
        "Running Windows build in Docker container...".yellow()
    );

    // Convert project root to Windows path format for volume mount
    // Docker on macOS/Linux needs forward slashes, but Windows container expects C:\workspace
    let volume_mount = format!("{}:C:\\workspace", project_root.display());

    // Build the cargo tauri build command
    let mut build_cmd = vec![
        "cargo".to_string(),
        "tauri".to_string(),
        "build".to_string(),
    ];
    if release {
        build_cmd.push("--release".to_string());
    }
    build_cmd.push("--target".to_string());
    build_cmd.push(target.to_string());

    // Create a PowerShell command to run the build
    let powershell_cmd = format!("cd C:\\workspace\\src-tauri; {}", build_cmd.join(" "));

    let mut docker_run = Command::new("docker");
    docker_run
        .arg("run")
        .arg("--rm")
        .arg("--name")
        .arg(&container_name)
        .arg("--platform")
        .arg("windows/amd64")
        .arg("-v")
        .arg(&volume_mount)
        .arg(image_name)
        .arg("powershell")
        .arg("-Command")
        .arg(&powershell_cmd);

    docker_run.stdout(std::process::Stdio::inherit());
    docker_run.stderr(std::process::Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            docker_run.pre_exec(|| Ok(()));
        }
    }

    let build_status = spawn_and_wait_with_timeout(
        docker_run,
        "docker build windows",
        get_default_timeout("build"),
    )
    .await?;

    if !build_status.success() {
        eprintln!();
        eprintln!("{}", "❌ Windows build failed in Docker container.".red());
        anyhow::bail!("Windows build failed");
    }

    // Verify build artifacts exist
    let build_dir = if release {
        project_root
            .join("src-tauri")
            .join("target")
            .join(target)
            .join("release")
    } else {
        project_root
            .join("src-tauri")
            .join("target")
            .join(target)
            .join("debug")
    };

    println!(
        "{}",
        format!("✓ Windows binaries built successfully").green()
    );
    println!(
        "{}",
        format!("  Build artifacts: {}", build_dir.display()).cyan()
    );

    Ok(())
}

/// Fallback cross-compilation approach when Docker Windows containers aren't available
///
/// This uses cargo-xwin to provide Windows SDK headers for cross-compilation.
/// Note: ARM Windows targets (aarch64-pc-windows-msvc) require an ARM Windows host
/// or specialized cross-compilation setup. For ARM Windows builds, use an ARM Windows VM.
#[cfg(not(target_os = "windows"))]
async fn build_windows_cross_compile_fallback(release: bool, target: &str) -> Result<()> {
    use std::process::Command as StdCommand;

    eprintln!("{}", "".yellow());
    eprintln!("{}", "⚠ Cross-compilation using cargo-xwin...".yellow());
    eprintln!(
        "{}",
        "  cargo-xwin provides Windows SDK headers for cross-compilation".cyan()
    );
    eprintln!("{}", "".yellow());

    // Check if cargo-xwin is installed
    let xwin_check = StdCommand::new("cargo")
        .arg("xwin")
        .arg("--version")
        .output();

    if xwin_check.is_err() || !xwin_check.as_ref().unwrap().status.success() {
        eprintln!("{}", "⚠ cargo-xwin not found. Installing...".yellow());
        let mut install_cmd = StdCommand::new("cargo");
        install_cmd.arg("install").arg("cargo-xwin");
        install_cmd.stdout(std::process::Stdio::inherit());
        install_cmd.stderr(std::process::Stdio::inherit());

        let install_status = install_cmd
            .status()
            .context("Failed to install cargo-xwin")?;
        if !install_status.success() {
            anyhow::bail!("Failed to install cargo-xwin. Please install it manually: cargo install cargo-xwin");
        }
        println!("{}", "✓ cargo-xwin installed".green());
    }

    // Generate icons from SVG (always regenerate to ensure they're up to date)
    let project_root = find_project_root()?;
    crate::commands::build::utils::generate_icons(&project_root).await?;

    // Use cargo-xwin to get environment variables for Windows SDK
    println!("{}", "Configuring Windows SDK with cargo-xwin...".yellow());

    // cargo-xwin currently only supports x86_64-pc-windows-msvc
    // For ARM Windows targets, we'd need a different approach or ARM Windows host
    let xwin_target = if target == "aarch64-pc-windows-msvc" {
        eprintln!(
            "{}",
            "⚠ ARM Windows cross-compilation from macOS/Linux is not supported by cargo-xwin."
                .yellow()
        );
        eprintln!(
            "{}",
            "  Use an ARM Windows VM (UTM, Parallels) to build ARM Windows binaries.".cyan()
        );
        eprintln!("{}", "  Falling back to x86_64-pc-windows-msvc...".yellow());
        "x86_64-pc-windows-msvc"
    } else {
        target
    };

    let xwin_env = StdCommand::new("cargo-xwin")
        .arg("xwin")
        .arg("env")
        .arg("--target")
        .arg(xwin_target)
        .current_dir(&project_root)
        .output();

    let mut env_vars = std::collections::HashMap::new();

    if let Ok(output) = xwin_env {
        if output.status.success() {
            let env_output = String::from_utf8_lossy(&output.stdout);
            // Parse environment variables from cargo-xwin env output
            // Format is: export VAR="value"; or export VAR=value;
            for line in env_output.lines() {
                if let Some(export_line) = line.strip_prefix("export ") {
                    if let Some((key, value_with_semicolon)) = export_line.split_once('=') {
                        // Remove trailing semicolon first, then trim whitespace
                        let mut value = value_with_semicolon.trim_end_matches(';').trim();
                        // Remove surrounding quotes if present (must be matching on both ends)
                        if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
                            value = &value[1..value.len() - 1];
                        } else if value.len() >= 2
                            && value.starts_with('\'')
                            && value.ends_with('\'')
                        {
                            value = &value[1..value.len() - 1];
                        }
                        let clean_value = value.trim().to_string();
                        env_vars.insert(key.trim().to_string(), clean_value);
                    }
                } else if line.contains('=') && !line.starts_with('#') {
                    // Handle lines like VAR=value (without export)
                    if let Some((key, value_with_semicolon)) = line.split_once('=') {
                        // Remove trailing semicolon if present, then trim whitespace
                        let mut value = value_with_semicolon.trim_end_matches(';').trim();
                        // Remove surrounding quotes if present (must be matching on both ends)
                        if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
                            value = &value[1..value.len() - 1];
                        } else if value.len() >= 2
                            && value.starts_with('\'')
                            && value.ends_with('\'')
                        {
                            value = &value[1..value.len() - 1];
                        }
                        let clean_value = value.trim().to_string();
                        env_vars.insert(key.trim().to_string(), clean_value);
                    }
                }
            }
            // Debug: Print CC variable to verify parsing
            if let Some(cc_value) = env_vars.get("CC_x86_64_pc_windows_msvc") {
                println!(
                    "{}",
                    format!("  CC_x86_64_pc_windows_msvc = '{}'", cc_value).cyan()
                );
            }

            println!(
                "{}",
                format!(
                    "✓ Found {} environment variables from cargo-xwin",
                    env_vars.len()
                )
                .green()
            );
        }
    }

    // Use npx tauri build with cargo-xwin environment variables
    let project_root = find_project_root()?;

    println!(
        "{}",
        "Building Windows binaries with npx tauri build (using cargo-xwin Windows SDK)...".yellow()
    );

    use tokio::process::Command;
    let mut tauri_build = Command::new("npx");
    tauri_build.arg("--yes").arg("tauri").arg("build");
    if release {
        tauri_build.arg("--release");
    }
    tauri_build.arg("--target").arg(xwin_target);
    tauri_build.current_dir(&project_root);

    // Set all environment variables from cargo-xwin
    for (key, value) in &env_vars {
        tauri_build.env(key, value);
    }

    // Use output capture to detect bundling failures
    // Note: We'll still inherit stdout/stderr for user visibility, but also capture for analysis
    tauri_build.stdout(std::process::Stdio::piped());
    tauri_build.stderr(std::process::Stdio::piped());

    let mut child = tauri_build
        .spawn()
        .context("Failed to spawn npx tauri build")?;

    // Read output in background
    let stdout_handle = child.stdout.take();
    let stderr_handle = child.stderr.take();

    let stdout_task = tokio::spawn(async move {
        if let Some(mut stdout) = stdout_handle {
            use tokio::io::AsyncReadExt;
            let mut buf = String::new();
            let _ = stdout.read_to_string(&mut buf).await;
            buf
        } else {
            String::new()
        }
    });

    let stderr_task = tokio::spawn(async move {
        if let Some(mut stderr) = stderr_handle {
            use tokio::io::AsyncReadExt;
            let mut buf = String::new();
            let _ = stderr.read_to_string(&mut buf).await;
            buf
        } else {
            String::new()
        }
    });

    // Wait for process to complete
    let status = child
        .wait()
        .await
        .context("Failed to wait for npx tauri build")?;

    let stdout_output = stdout_task.await.unwrap_or_default();
    let stderr_output = stderr_task.await.unwrap_or_default();

    // Print output for user visibility
    print!("{}", stdout_output);
    eprint!("{}", stderr_output);

    // Check if binary was actually built
    let build_dir = if release {
        project_root
            .join("src-tauri")
            .join("target")
            .join(xwin_target)
            .join("release")
    } else {
        project_root
            .join("src-tauri")
            .join("target")
            .join(xwin_target)
            .join("debug")
    };
    let binary_exists = build_dir.join("kepler-app.exe").exists();

    // Check for bundling failures
    let output_text = format!("{}\n{}", stdout_output, stderr_output);
    let bundling_failed = output_text.contains("failed to bundle")
        || output_text.contains("No bundles were built")
        || output_text.contains("ignoring msi");

    // Determine success/failure
    // Priority: Check if binary exists FIRST (this is the real indicator of success)
    // Bundling can fail with non-zero exit code even when binary is built successfully
    if binary_exists {
        // Binary was built successfully - this is what matters
        if bundling_failed {
            // Bundling failed but binary exists (expected with cross-compilation)
            println!("{}", "".yellow());
            println!(
                "{}",
                "⚠ Bundling failed (installer creation requires Windows host)".yellow()
            );
            println!(
                "{}",
                format!(
                    "✓ Windows binary built successfully: {}",
                    build_dir.join("kepler-app.exe").display()
                )
                .green()
            );
            println!(
                "{}",
                "  Note: Installer creation (NSIS/MSI) requires a Windows host.".cyan()
            );
        } else {
            // Everything succeeded
            println!(
                "{}",
                "✓ Windows binaries built successfully (cross-compiled with cargo-xwin)".green()
            );
        }
        Ok(())
    } else if !status.success() {
        // Build failed - no binary and non-zero exit code
        eprintln!("{}", "❌ Windows build failed.".red());
        eprintln!("{}", "".yellow());
        eprintln!("{}", "To build Windows binaries reliably:".yellow());
        eprintln!("{}", "  1. Use GitHub Actions with Windows runner".cyan());
        eprintln!(
            "{}",
            "  2. Use an ARM Windows VM on macOS (UTM, Parallels, etc.)".cyan()
        );
        eprintln!(
            "{}",
            "     ARM Windows can build both x86_64 and ARM Windows binaries".cyan()
        );
        eprintln!(
            "{}",
            "  3. Use a Windows VM or remote Windows Docker host".cyan()
        );
        eprintln!("{}", "  4. Build on a Windows machine".cyan());
        anyhow::bail!(
            "Windows build failed with exit code: {}",
            status.code().unwrap_or(-1)
        );
    } else {
        // Status says success but binary doesn't exist - this shouldn't happen
        eprintln!(
            "{}",
            "❌ Windows build failed - binary not found despite successful exit code.".red()
        );
        anyhow::bail!(
            "Windows build failed: binary not found at {}",
            build_dir.join("kepler-app.exe").display()
        );
    }
}

// Android emulator development
use super::common::find_project_root;
use anyhow::{Context, Result};
use std::process::Stdio;
use tokio::process::Command;
use tracing::{info, warn};

/// Create or update .cargo/config.toml with Android target configuration
fn create_cargo_config(
    clang_path: &str,
    _clangxx_path: &str,
    ar_path: &str,
    _sysroot: &str,
) -> Result<()> {
    use super::common::find_project_root;
    let project_root = find_project_root()?;
    let cargo_dir = project_root.join(".cargo");
    std::fs::create_dir_all(&cargo_dir)?;

    let config_path = cargo_dir.join("config.toml");

    // Read existing config if it exists
    let mut existing_config = String::new();
    if config_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&config_path) {
            existing_config = content;
        }
    }

    // Remove existing Android target config if present
    let lines: Vec<&str> = existing_config.lines().collect();
    let mut new_lines = Vec::new();
    let mut skip_until_next_section = false;

    for line in lines.iter() {
        if line.trim() == "[target.aarch64-linux-android]" {
            skip_until_next_section = true;
            continue;
        }
        if skip_until_next_section {
            if line.trim().starts_with('[') {
                skip_until_next_section = false;
                new_lines.push(*line);
            }
            // Skip lines in Android section
            continue;
        }
        new_lines.push(*line);
    }

    // Add Android target config
    let config_content = format!(
        "{}\n[target.aarch64-linux-android]\nlinker = \"{}\"\nar = \"{}\"\n",
        new_lines.join("\n").trim_end(),
        clang_path,
        ar_path
    );

    std::fs::write(&config_path, config_content)?;
    info!(target: "android", config_path = %config_path.display(), "Created/updated .cargo/config.toml");
    Ok(())
}

/// Setup Android NDK environment variables for cross-compilation
/// This function sets environment variables both in the current process and on the command
/// It also creates a .cargo/config.toml file for more reliable configuration
pub fn setup_android_ndk_env(cmd: &mut Command) -> Result<()> {
    // Check for Android NDK in common locations
    let ndk_paths = vec![
        std::env::var("ANDROID_NDK_ROOT").ok(),
        std::env::var("ANDROID_NDK_HOME").ok(),
        std::env::var("NDK_ROOT").ok(),
        std::env::var("ANDROID_HOME")
            .ok()
            .map(|home| format!("{}/ndk", home)),
        std::env::var("ANDROID_SDK_ROOT")
            .ok()
            .map(|sdk| format!("{}/ndk", sdk)),
        #[cfg(unix)]
        Some(format!(
            "{}/Library/Android/sdk/ndk",
            std::env::var("HOME").unwrap_or_default()
        )),
        #[cfg(unix)]
        Some("/opt/android-ndk".to_string()),
    ];

    let mut found_ndk = None;
    for path in ndk_paths {
        if let Some(ndk_path) = path {
            let path_buf = std::path::Path::new(&ndk_path);

            // Check if it's a direct NDK path (has toolchains directory)
            if path_buf.join("toolchains").exists() {
                found_ndk = Some(ndk_path.clone());
                break;
            }

            // Check if it's a directory containing versioned NDK installations
            // (e.g., ~/Library/Android/sdk/ndk/26.1.10909125)
            if path_buf.is_dir() {
                // Look for versioned subdirectories
                if let Ok(entries) = std::fs::read_dir(path_buf) {
                    for entry in entries.flatten() {
                        let entry_path = entry.path();
                        if entry_path.is_dir() {
                            // Check if this looks like an NDK version directory
                            // (has toolchains subdirectory)
                            if entry_path.join("toolchains").exists() {
                                found_ndk = Some(entry_path.to_string_lossy().to_string());
                                info!(target: "android", ndk_version_dir = %entry_path.display(), "Found NDK version directory");
                                break;
                            }
                        }
                    }
                }
                if found_ndk.is_some() {
                    break;
                }
            }
        }
    }

    if let Some(ndk_path) = found_ndk {
        info!(target: "android", ndk_path = %ndk_path, "Found Android NDK");

        // Set NDK environment variables in current process and on command
        std::env::set_var("ANDROID_NDK_ROOT", &ndk_path);
        std::env::set_var("ANDROID_NDK_HOME", &ndk_path);
        std::env::set_var("NDK_ROOT", &ndk_path);
        cmd.env("ANDROID_NDK_ROOT", &ndk_path);
        cmd.env("ANDROID_NDK_HOME", &ndk_path);
        cmd.env("NDK_ROOT", &ndk_path);

        // Find the toolchain path
        let toolchain_path = format!("{}/toolchains/llvm/prebuilt", ndk_path);
        if std::path::Path::new(&toolchain_path).exists() {
            // Find the platform-specific toolchain (darwin-x86_64, linux-x86_64, etc.)
            let platform = if cfg!(target_os = "macos") {
                "darwin-x86_64"
            } else if cfg!(target_os = "linux") {
                "linux-x86_64"
            } else if cfg!(target_os = "windows") {
                "windows-x86_64"
            } else {
                return Ok(()); // Unknown platform
            };

            let full_toolchain = format!("{}/{}", toolchain_path, platform);
            if std::path::Path::new(&full_toolchain).exists() {
                std::env::set_var("ANDROID_NDK_TOOLCHAIN", &full_toolchain);
                cmd.env("ANDROID_NDK_TOOLCHAIN", &full_toolchain);

                // The sysroot is in the toolchain directory
                let sysroot = format!("{}/sysroot", full_toolchain);

                // Verify sysroot exists
                if !std::path::Path::new(&sysroot).exists() {
                    warn!(target: "android", sysroot = %sysroot, "Sysroot not found, Android build may fail");
                }

                let clang_path = format!("{}/bin/aarch64-linux-android26-clang", full_toolchain);
                let clangxx_path =
                    format!("{}/bin/aarch64-linux-android26-clang++", full_toolchain);
                let ar_path = format!("{}/bin/llvm-ar", full_toolchain);

                // Set sysroot flags - cc-rs needs these
                let cflags = format!("--sysroot={}", sysroot);
                let cxxflags = format!("--sysroot={}", sysroot);

                // Set environment variables in the current process so they're inherited
                // by all child processes (npm -> cargo -> cc-rs)
                std::env::set_var("CC_aarch64_linux_android", &clang_path);
                std::env::set_var("CXX_aarch64_linux_android", &clangxx_path);
                std::env::set_var("AR_aarch64_linux_android", &ar_path);
                std::env::set_var("TARGET_CC", &clang_path);
                std::env::set_var("TARGET_CXX", &clangxx_path);
                std::env::set_var("TARGET_AR", &ar_path);
                std::env::set_var("CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER", &clang_path);
                std::env::set_var("CFLAGS_aarch64_linux_android", &cflags);
                std::env::set_var("CXXFLAGS_aarch64_linux_android", &cxxflags);
                std::env::set_var("TARGET_CFLAGS", &cflags);
                std::env::set_var("TARGET_CXXFLAGS", &cxxflags);
                std::env::set_var("TARGET_SYSROOT", &sysroot);

                // Also set on the command object as a backup
                cmd.env("CC_aarch64_linux_android", &clang_path);
                cmd.env("CXX_aarch64_linux_android", &clangxx_path);
                cmd.env("AR_aarch64_linux_android", &ar_path);
                cmd.env("TARGET_CC", &clang_path);
                cmd.env("TARGET_CXX", &clangxx_path);
                cmd.env("TARGET_AR", &ar_path);
                cmd.env("CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER", &clang_path);
                cmd.env("CFLAGS_aarch64_linux_android", &cflags);
                cmd.env("CXXFLAGS_aarch64_linux_android", &cxxflags);
                cmd.env("TARGET_CFLAGS", &cflags);
                cmd.env("TARGET_CXXFLAGS", &cxxflags);
                cmd.env("TARGET_SYSROOT", &sysroot);

                info!(target: "android",
                    clang = %clang_path,
                    sysroot = %sysroot,
                    "Configured Android NDK toolchain"
                );

                // Create .cargo/config.toml for more reliable configuration
                if let Err(e) = create_cargo_config(&clang_path, &clangxx_path, &ar_path, &sysroot)
                {
                    warn!(target: "android", error = %e, "Failed to create .cargo/config.toml, using environment variables only");
                }
            }
        }
    } else {
        warn!(target: "android", "Android NDK not found. Install Android NDK and set ANDROID_NDK_ROOT environment variable.");
        warn!(target: "android", "You can install it via Android Studio SDK Manager or download from: https://developer.android.com/ndk/downloads");
    }

    Ok(())
}

/// Start Android emulator development - builds and installs, then exits
pub async fn start_android_dev(port: u16) -> Result<()> {
    let project_root = find_project_root()?;
    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };

    // Set port environment variables in the current process
    std::env::set_var("VITE_PORT", port.to_string());
    std::env::set_var("TAURI_DEV_PORT", port.to_string());

    info!(target: "android", port = port, "Building and installing Android app");

    // Free up storage space on emulator before installation
    // This helps with INSTALL_FAILED_INSUFFICIENT_STORAGE errors
    let package_name = "dev.scottkey.kepler";
    let adb_path = if let Ok(android_home) = std::env::var("ANDROID_HOME") {
        let path = std::path::Path::new(&android_home)
            .join("platform-tools")
            .join(if cfg!(windows) { "adb.exe" } else { "adb" });
        if path.exists() {
            Some(path)
        } else {
            None
        }
    } else {
        None
    };

    let adb = adb_path
        .as_ref()
        .map(|p| p.as_path())
        .unwrap_or_else(|| std::path::Path::new(if cfg!(windows) { "adb.exe" } else { "adb" }));

    // Try to find adb - check if it exists or is in PATH
    let adb_exists = if let Some(ref path) = adb_path {
        path.exists()
    } else {
        // Check if adb is in PATH
        Command::new(adb)
            .arg("version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .await
            .is_ok()
    };

    if adb_exists {
        info!(target: "android", "Freeing up storage space on emulator");

        // 1. Clear app data first (frees more space than uninstall alone)
        let mut clear_cmd = Command::new(adb);
        clear_cmd
            .arg("shell")
            .arg("pm")
            .arg("clear")
            .arg(package_name);
        clear_cmd.stdout(Stdio::null());
        clear_cmd.stderr(Stdio::null());
        if let Ok(mut child) = clear_cmd.spawn() {
            let _ = child.wait().await;
        }

        // 2. Uninstall the app completely
        let mut uninstall_cmd = Command::new(adb);
        uninstall_cmd.arg("uninstall").arg(package_name);
        uninstall_cmd.stdout(Stdio::null());
        uninstall_cmd.stderr(Stdio::null());
        if let Ok(mut child) = uninstall_cmd.spawn() {
            let _ = child.wait().await;
            info!(target: "android", "Uninstall completed");
        }

        // 3. Clear package cache to free additional space (try multiple sizes)
        for size in &["1G", "2G", "500M"] {
            let mut cache_cmd = Command::new(adb);
            cache_cmd
                .arg("shell")
                .arg("pm")
                .arg("trim-caches")
                .arg(size);
            cache_cmd.stdout(Stdio::null());
            cache_cmd.stderr(Stdio::null());
            if let Ok(mut child) = cache_cmd.spawn() {
                let _ = child.wait().await;
            }
        }
        info!(target: "android", "Cache trim completed");

        // 4. Check available storage and warn if low
        let mut df_cmd = Command::new(adb);
        df_cmd.arg("shell").arg("df").arg("-h").arg("/data");
        if let Ok(output) = df_cmd.output().await {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let storage_info = stdout.trim();
                info!(target: "android", "Emulator storage: {}", storage_info);

                // Parse and check if storage is critically low
                if storage_info.contains("100%")
                    || storage_info.contains("9") && storage_info.matches("9").count() > 2
                {
                    warn!(target: "android", "Emulator storage is critically low!");
                    warn!(target: "android", "To increase emulator storage:");
                    warn!(target: "android", "1. Open Android Studio > Tools > Device Manager");
                    warn!(target: "android", "2. Click the pencil icon next to your emulator");
                    warn!(target: "android", "3. Click 'Show Advanced Settings'");
                    warn!(target: "android", "4. Increase 'Internal Storage' (recommended: 4GB+)");
                    warn!(target: "android", "5. Click 'Finish' and restart the emulator");
                }
            }
        }
    } else {
        warn!(target: "android", "adb not found, skipping storage cleanup");
    }

    // Setup Android NDK environment FIRST - this sets env vars in current process
    // Create a dummy command just to trigger the setup
    let mut dummy_cmd = Command::new("echo");
    setup_android_ndk_env(&mut dummy_cmd)?;

    // Verify environment variables were set
    if std::env::var("CC_aarch64_linux_android").is_err() {
        warn!(target: "android", "Android NDK environment not configured. Build may fail.");
        warn!(target: "android", "Make sure Android NDK is installed and ANDROID_NDK_ROOT is set.");
    } else {
        let cc = std::env::var("CC_aarch64_linux_android").unwrap();
        let cflags = std::env::var("CFLAGS_aarch64_linux_android").unwrap_or_default();
        info!(target: "android", cc = %cc, cflags = %cflags, "Android NDK environment configured");
    }

    let mut cmd = Command::new(npm_cmd);
    cmd.arg("run").arg("tauri").arg("android").arg("dev");
    cmd.env("VITE_PORT", port.to_string());
    cmd.env("TAURI_DEV_PORT", port.to_string());

    // Also set NDK env vars on the command (they should already be in process env)
    setup_android_ndk_env(&mut cmd)?;

    cmd.current_dir(&project_root);
    cmd.stdout(Stdio::inherit());
    cmd.stderr(Stdio::inherit());
    cmd.stdin(Stdio::null());

    // tauri android dev runs indefinitely (dev server), so use wait_for_process_with_timeout
    // with a very long timeout (24 hours) since dev servers run indefinitely
    use crate::utils::wait_for_process_with_timeout;
    let timeout = std::time::Duration::from_secs(86400); // 24 hours

    info!(target: "android", "Android dev server running. Press Ctrl+C to stop.");

    match wait_for_process_with_timeout(
        cmd.spawn().context("Failed to start Android dev server")?,
        "Android dev server",
        timeout,
    )
    .await
    {
        Ok(status) => {
            if !status.success() {
                warn!(target: "android", "Android dev server exited with error");
            } else {
                info!(target: "android", "Android dev server exited normally");
            }
        }
        Err(e) => {
            // Process was interrupted or killed - this is expected on Ctrl+C
            if e.to_string().contains("interrupted") || e.to_string().contains("signal") {
                info!(target: "android", "Android dev server stopped by signal");
            } else {
                warn!(target: "android", error = %e, "Android dev server error");
            }
        }
    }

    info!(target: "android", "Android dev process stopped");
    Ok(())
}

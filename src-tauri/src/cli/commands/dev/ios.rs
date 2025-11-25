// iOS simulator development
use super::common::{find_project_root, kill_port_processes};
use crate::utils::spawn_and_wait_with_timeout;
use anyhow::{Context, Result};
use colored::Colorize;
use serde_json;
use std::process::Command as StdCommand;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use toml;
use tracing::{info, warn};

/// iOS configuration from Cargo.toml
#[derive(Debug, Clone)]
struct IosConfig {
    simulator: Option<String>,
    ios_version: Option<String>,
    ipados_version: Option<String>,
}

/// Get iOS configuration from Cargo.toml
fn get_ios_config_from_toml() -> IosConfig {
    use super::common::find_project_root;
    let project_root = match find_project_root() {
        Ok(root) => root,
        Err(_) => {
            return IosConfig {
                simulator: None,
                ios_version: None,
                ipados_version: None,
            }
        }
    };

    let cargo_toml_path = project_root.join("src-tauri").join("Cargo.toml");
    if !cargo_toml_path.exists() {
        return IosConfig {
            simulator: None,
            ios_version: None,
            ipados_version: None,
        };
    }

    let cargo_toml_content = match std::fs::read_to_string(&cargo_toml_path) {
        Ok(content) => content,
        Err(_) => {
            return IosConfig {
                simulator: None,
                ios_version: None,
                ipados_version: None,
            }
        }
    };

    // Parse TOML to find [package.metadata.kepler.ios] section
    if let Ok(cargo_toml) = toml::from_str::<toml::Value>(&cargo_toml_content) {
        if let Some(package) = cargo_toml.get("package") {
            if let Some(metadata) = package.get("metadata") {
                if let Some(kepler) = metadata.get("kepler") {
                    if let Some(ios) = kepler.get("ios") {
                        // Support both old "default_simulator" and new "simulator" for backward compatibility
                        let simulator = ios
                            .get("simulator")
                            .or_else(|| ios.get("default_simulator"))
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string());

                        let ios_version = ios
                            .get("ios_version")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string());

                        let ipados_version = ios
                            .get("ipados_version")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string());

                        return IosConfig {
                            simulator,
                            ios_version,
                            ipados_version,
                        };
                    }
                }
            }
        }
    }

    IosConfig {
        simulator: None,
        ios_version: None,
        ipados_version: None,
    }
}

/// Check if an iOS runtime version is available
fn is_ios_runtime_available(version: &str) -> bool {
    let runtime_list_output = match StdCommand::new("xcrun")
        .args(&["simctl", "runtime", "list"])
        .output()
    {
        Ok(output) => output,
        Err(_) => return false,
    };

    if !runtime_list_output.status.success() {
        return false;
    }

    let runtime_list_str = String::from_utf8_lossy(&runtime_list_output.stdout);
    // Look for the version in the runtime list
    // Runtimes are listed with format like "iOS 18.4" or "com.apple.CoreSimulator.SimRuntime.iOS-18-4"
    runtime_list_str.contains(&format!("iOS {}", version))
        || runtime_list_str.contains(&format!("iOS-{}", version.replace('.', "-")))
}

/// Download iOS runtime with CLI feedback
async fn download_ios_runtime(version: &str, is_ipad: bool) -> Result<()> {
    let os_name = if is_ipad { "iPadOS" } else { "iOS" };
    info!(
        target: "ios",
        os = os_name,
        version = version,
        "iOS runtime {} {} not found, downloading...",
        os_name,
        version
    );

    println!(
        "{}",
        format!(
            "Downloading {} {} runtime (this may take several minutes)...",
            os_name, version
        )
        .yellow()
    );

    // Use xcrun simctl runtime add to download the runtime
    // The runtime identifier format is typically "iOS-<version>" or "com.apple.CoreSimulator.SimRuntime.iOS-<version>"
    let runtime_identifier = format!("iOS {}", version);

    let mut download_cmd = Command::new("xcrun");
    download_cmd
        .arg("simctl")
        .arg("runtime")
        .arg("add")
        .arg(&runtime_identifier);
    download_cmd.stdout(Stdio::inherit());
    download_cmd.stderr(Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            download_cmd.pre_exec(|| Ok(()));
        }
    }

    let status = download_cmd
        .status()
        .await
        .context("Failed to start runtime download")?;

    if !status.success() {
        // Try alternative format
        let alt_runtime_identifier = format!(
            "com.apple.CoreSimulator.SimRuntime.iOS-{}",
            version.replace('.', "-")
        );
        info!(
            target: "ios",
            "Trying alternative runtime identifier: {}",
            alt_runtime_identifier
        );

        let mut alt_download_cmd = Command::new("xcrun");
        alt_download_cmd
            .arg("simctl")
            .arg("runtime")
            .arg("add")
            .arg(&alt_runtime_identifier);
        alt_download_cmd.stdout(Stdio::inherit());
        alt_download_cmd.stderr(Stdio::inherit());

        #[cfg(unix)]
        {
            unsafe {
                alt_download_cmd.pre_exec(|| Ok(()));
            }
        }

        let alt_status = alt_download_cmd
            .status()
            .await
            .context("Failed to start runtime download with alternative identifier")?;

        if !alt_status.success() {
            anyhow::bail!(
                "Failed to download {} {} runtime. You may need to download it manually via Xcode > Settings > Platforms",
                os_name,
                version
            );
        }
    }

    println!(
        "{}",
        format!("✓ {} {} runtime downloaded successfully", os_name, version).green()
    );
    info!(
        target: "ios",
        os = os_name,
        version = version,
        "Runtime download complete"
    );

    Ok(())
}

/// Ensure iOS runtime is available, downloading if necessary
async fn ensure_ios_runtime(version: &str, is_ipad: bool) -> Result<()> {
    if is_ios_runtime_available(version) {
        return Ok(());
    }

    download_ios_runtime(version, is_ipad).await
}

/// Start iOS simulator development with hot reloading - watches for changes and rebuilds/reinstalls
pub async fn start_ios_dev(port: u16) -> Result<()> {
    let project_root = find_project_root()?;

    info!(
        target: "ios",
        "Starting iOS simulator development"
    );

    // Check if iOS runtime is available and download if needed (Tauri will handle booting the simulator)
    let config = get_ios_config_from_toml();
    if let Some(ios_version) = &config.ios_version {
        let is_ipad = config
            .simulator
            .as_ref()
            .map(|s| s.to_lowercase().contains("ipad"))
            .unwrap_or(false);
        ensure_ios_runtime(ios_version, is_ipad).await?;
    }
    if let Some(ipados_version) = &config.ipados_version {
        ensure_ios_runtime(ipados_version, true).await?;
    }

    // Set port environment variables
    std::env::set_var("VITE_PORT", port.to_string());
    std::env::set_var("TAURI_DEV_PORT", port.to_string());

    // Aggressively kill any processes using the port BEFORE starting anything
    info!(
        target: "ios",
        port = port,
        "Killing all processes on port"
    );
    kill_port_processes(port).await;

    // Wait a bit longer to ensure processes are fully killed
    tokio::time::sleep(Duration::from_secs(1)).await;

    // Verify port is free
    if let Ok(output) = StdCommand::new("lsof")
        .args(&["-ti", &format!(":{}", port)])
        .output()
    {
        if !output.stdout.is_empty() {
            warn!(
                target: "ios",
                port = port,
                "Port still in use after killing processes, trying again"
            );
            kill_port_processes(port).await;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    // Boot the simulator before Tauri tries to install the app
    // Tauri's iOS dev command may not always boot the simulator, so we do it explicitly
    info!(target: "ios", "Ensuring iOS simulator is booted");

    let simulator_device_id = if let Some(simulator) = &config.simulator {
        // Find the device ID for the configured simulator
        let list_output = StdCommand::new("xcrun")
            .args(&["simctl", "list", "devices", "available"])
            .output()
            .context("Failed to list available simulators")?;

        let list_str = String::from_utf8_lossy(&list_output.stdout);
        let mut device_id = None;

        // Look for the simulator by name
        for line in list_str.lines() {
            if line.contains(simulator) && line.contains("(") && line.contains(")") {
                // Extract device ID from line like "iPhone 15 Pro (AB68A9BD-064E-4AA9-9D5E-E1DD4A3393C8) (Shutdown)"
                if let Some(start) = line.find('(') {
                    if let Some(end) = line[start + 1..].find(')') {
                        let id = &line[start + 1..start + 1 + end];
                        if id.len() == 36 {
                            // UUID length
                            device_id = Some(id.to_string());
                            break;
                        }
                    }
                }
            }
        }

        device_id
    } else {
        // No simulator specified, find a default iPhone simulator
        let list_output = StdCommand::new("xcrun")
            .args(&["simctl", "list", "devices", "available"])
            .output()
            .context("Failed to list available simulators")?;

        let list_str = String::from_utf8_lossy(&list_output.stdout);
        let mut device_id = None;

        // Look for any iPhone simulator (prefer newer ones)
        for line in list_str.lines() {
            if line.contains("iPhone")
                && !line.contains("iPad")
                && line.contains("(")
                && line.contains(")")
            {
                if let Some(start) = line.find('(') {
                    if let Some(end) = line[start + 1..].find(')') {
                        let id = &line[start + 1..start + 1 + end];
                        if id.len() == 36 {
                            // UUID length
                            device_id = Some(id.to_string());
                            // Prefer newer devices, but take the first one we find
                            if line.contains("iPhone 16") || line.contains("iPhone 17") {
                                break;
                            }
                        }
                    }
                }
            }
        }

        device_id
    };

    if let Some(device_id) = simulator_device_id {
        // Check if simulator is already booted
        let booted_output = StdCommand::new("xcrun")
            .args(&["simctl", "list", "devices", "booted"])
            .output()
            .context("Failed to check booted simulators")?;

        let booted_str = String::from_utf8_lossy(&booted_output.stdout);
        let is_booted = booted_str.contains(&device_id);

        if !is_booted {
            info!(target: "ios", device_id = %device_id, "Booting iOS simulator");
            let boot_status = StdCommand::new("xcrun")
                .args(&["simctl", "boot", &device_id])
                .output()
                .context("Failed to boot simulator")?;

            if !boot_status.status.success() {
                // Boot might fail if simulator is already booting, check again
                tokio::time::sleep(Duration::from_secs(2)).await;
                let booted_check = StdCommand::new("xcrun")
                    .args(&["simctl", "list", "devices", "booted"])
                    .output();

                if let Ok(check_output) = booted_check {
                    let check_str = String::from_utf8_lossy(&check_output.stdout);
                    if !check_str.contains(&device_id) {
                        warn!(target: "ios", device_id = %device_id, "Failed to boot simulator, but continuing anyway");
                    } else {
                        info!(target: "ios", device_id = %device_id, "Simulator booted successfully");
                    }
                }
            } else {
                info!(target: "ios", device_id = %device_id, "Simulator booted successfully");
                // Wait a bit for simulator to fully start
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        } else {
            info!(target: "ios", device_id = %device_id, "Simulator already booted");
        }
    } else {
        warn!(target: "ios", "Could not find simulator device ID, Tauri will attempt to boot automatically");
    }

    // Use Tauri's iOS dev command - it handles building and hot reload
    info!(
        target: "ios",
        port = port,
        "Starting Tauri iOS dev server"
    );

    // Update tauri.conf.json to use the correct port
    // Tauri reads devUrl from the config file to know which port to wait for
    // We'll restore it when the process exits
    let tauri_conf_path = project_root.join("src-tauri").join("tauri.conf.json");
    let original_conf_content = if tauri_conf_path.exists() {
        let content =
            std::fs::read_to_string(&tauri_conf_path).context("Failed to read tauri.conf.json")?;

        // Parse JSON and update devUrl
        let mut conf: serde_json::Value =
            serde_json::from_str(&content).context("Failed to parse tauri.conf.json")?;

        if let Some(build) = conf.get_mut("build") {
            if let Some(build_obj) = build.as_object_mut() {
                build_obj.insert(
                    "devUrl".to_string(),
                    serde_json::Value::String(format!("http://localhost:{}", port)),
                );
            }
        }

        // Write back the updated config
        let updated_conf = serde_json::to_string_pretty(&conf)
            .context("Failed to serialize updated tauri.conf.json")?;
        std::fs::write(&tauri_conf_path, updated_conf)
            .context("Failed to write updated tauri.conf.json")?;

        info!(target: "ios", port = port, "Updated tauri.conf.json devUrl to port {}", port);

        Some(content) // Store original for restoration
    } else {
        None
    };

    let npm_cmd = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let mut tauri_cmd = Command::new(npm_cmd);

    // Build command: npm run tauri ios dev [DEVICE]
    let mut tauri_args = vec!["run", "tauri", "ios", "dev"];

    // Pass simulator configuration to Tauri if specified
    // Tauri's iOS dev command accepts device name as a positional argument
    if let Some(simulator) = &config.simulator {
        tauri_args.push("--");
        tauri_args.push(simulator);
        info!(target: "ios", device = %simulator, "Using configured simulator device: {}", simulator);
    }

    tauri_cmd.args(&tauri_args);
    tauri_cmd.current_dir(&project_root);
    tauri_cmd.env("VITE_PORT", port.to_string());
    tauri_cmd.env("TAURI_DEV_PORT", port.to_string());
    tauri_cmd.stdin(Stdio::null());
    tauri_cmd.stdout(Stdio::inherit());
    tauri_cmd.stderr(Stdio::inherit());

    // CRITICAL: The utility function handles process group management
    // It will ensure signals work and kill the entire process tree
    #[cfg(unix)]
    {
        unsafe {
            tauri_cmd.pre_exec(|| Ok(())); // Stay in same process group - utility will handle killing
        }
    }

    // Use the utility function to spawn and wait for the process with proper signal handling
    // Use a very long timeout (24 hours) since dev servers run indefinitely
    // The utility will still respond to signals immediately
    let timeout = Duration::from_secs(86400); // 24 hours
    info!(target: "ios", "Press Ctrl+C to stop");
    let _result =
        match spawn_and_wait_with_timeout(tauri_cmd, "Tauri iOS dev server", timeout).await {
            Ok(status) => {
                if !status.success() {
                    warn!(target: "ios", "Tauri iOS dev server exited with error");
                } else {
                    info!(target: "ios", "Tauri iOS dev server exited normally");
                }
            }
            Err(e) => {
                // Process was interrupted or killed - this is expected on Ctrl+C
                if e.to_string().contains("interrupted") || e.to_string().contains("signal") {
                    info!(target: "ios", "Tauri iOS dev server stopped by signal");
                } else {
                    warn!(target: "ios", error = %e, "Tauri iOS dev server error");
                }
            }
        };

    // Cleanup
    info!(target: "ios", "Stopping dev processes");
    kill_port_processes(port).await;

    // Restore original tauri.conf.json
    if let Some(original_content) = original_conf_content {
        if let Err(e) = std::fs::write(&tauri_conf_path, original_content) {
            warn!(target: "ios", error = %e, "Failed to restore original tauri.conf.json");
        } else {
            info!(target: "ios", "Restored original tauri.conf.json");
        }
    }

    info!(target: "ios", "iOS dev process stopped");
    Ok(())
}

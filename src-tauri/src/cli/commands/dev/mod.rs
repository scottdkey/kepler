// Main dev command handler
mod agent;
pub mod android;
mod cloud_server;
mod common;
mod ios;
mod linux;
mod mac;
mod ports;
mod tauri;
mod windows;

pub use common::find_project_root;
pub use ports::{get_dev_port, set_port_env};

use anyhow::Result;
use tracing::{info, warn};

/// Development mode: watch for file changes and automatically rebuild and install
/// Runs directly in the foreground so the user can see output and attach to it
pub async fn handle_dev(target: Option<crate::args::DevTarget>, cli_only: bool) -> Result<()> {
    // Kill any existing dev processes for THIS SPECIFIC TARGET only
    // This allows multiple dev processes to run simultaneously for different targets
    if let Some(ref dev_target) = target {
        info!(target: "cli", target = ?dev_target, "Checking for existing dev processes for this target...");
        if let Err(e) = common::kill_existing_dev_processes_for_target(dev_target).await {
            warn!(target: "cli", error = %e, "Failed to kill existing dev processes for target, continuing anyway");
        }
    } else {
        // For CLI-only dev (no target), kill any existing CLI-only processes
        info!(target: "cli", "Checking for existing CLI-only dev processes...");
        if let Err(e) =
            common::kill_existing_dev_processes_for_target(&crate::args::DevTarget::Tauri).await
        {
            warn!(target: "cli", error = %e, "Failed to kill existing CLI-only dev processes, continuing anyway");
        }
    }

    // Store PID in a target-specific file for easy tracking
    let current_pid = std::process::id();
    if let Ok(project_root) = find_project_root() {
        let pid_file = get_pid_file_path(&project_root, target.as_ref());
        if let Err(e) = std::fs::write(&pid_file, current_pid.to_string()) {
            warn!(target: "cli", error = %e, "Could not write PID file");
        }
    }

    // Handle platform-specific dev targets
    if let Some(dev_target) = &target {
        match dev_target {
            crate::args::DevTarget::Tauri => {
                // Run standard Tauri dev (browser/app)
                let port = get_dev_port(Some(dev_target));
                set_port_env(port);
                info!(target: "cli", port = port, "Starting Tauri app development");
                tauri::handle_dev_internal(false, port).await?;
                return Ok(());
            }
            crate::args::DevTarget::Ios => {
                let port = get_dev_port(Some(dev_target));
                set_port_env(port);
                info!(target: "cli", port = port, "Starting iOS simulator development");
                ios::start_ios_dev(port).await?;
                return Ok(());
            }
            crate::args::DevTarget::Android => {
                let port = get_dev_port(Some(dev_target));
                set_port_env(port);
                info!(target: "cli", port = port, "Starting Android emulator development");
                android::start_android_dev(port).await?;
                return Ok(());
            }
            crate::args::DevTarget::Mac => {
                let port = get_dev_port(Some(dev_target));
                set_port_env(port);
                info!(target: "cli", port = port, "Starting macOS app development");
                mac::start_mac_dev(port).await?;
                return Ok(());
            }
            crate::args::DevTarget::Windows => {
                let port = get_dev_port(Some(dev_target));
                set_port_env(port);
                info!(target: "cli", port = port, "Starting Windows app development");
                windows::start_windows_dev(port).await?;
                return Ok(());
            }
            crate::args::DevTarget::Linux { arch } => {
                let port = get_dev_port(Some(dev_target));
                set_port_env(port);
                info!(target: "cli", port = port, arch = %arch, "Starting Linux app development");
                linux::start_linux_dev(port, &arch).await?;
                return Ok(());
            }
            crate::args::DevTarget::Agent { no_ui } => {
                let port = get_dev_port(Some(dev_target));
                set_port_env(port);
                info!(target: "cli", port = port, no_ui = no_ui, "Starting agent development");
                agent::start_agent_dev(port, *no_ui).await?;
                return Ok(());
            }
            crate::args::DevTarget::Cloud => {
                let port = get_dev_port(Some(dev_target));
                set_port_env(port);
                info!(target: "cli", port = port, "Starting cloud server development");
                cloud_server::start_cloud_server_dev(port).await?;
                return Ok(());
            }
        }
    }

    // Run the dev handler directly in the foreground
    // This allows the user to see output and attach to the process
    // If no target is specified, ALWAYS run CLI-only (don't start Tauri app)
    // The --cli flag only matters when a target IS specified
    let should_build_cli_only = if target.is_none() {
        true // kepler dev without target = CLI only
    } else {
        cli_only // kepler dev <target> --cli = CLI only, otherwise run target
    };
    let port = get_dev_port(target.as_ref());
    set_port_env(port);
    tauri::handle_dev_internal(should_build_cli_only, port).await
}

/// Get the PID file path for a specific dev target
fn get_pid_file_path(
    project_root: &std::path::Path,
    target: Option<&crate::args::DevTarget>,
) -> std::path::PathBuf {
    let filename = if let Some(t) = target {
        match t {
            crate::args::DevTarget::Tauri => ".kepler-dev-tauri.pid",
            crate::args::DevTarget::Ios => ".kepler-dev-ios.pid",
            crate::args::DevTarget::Android => ".kepler-dev-android.pid",
            crate::args::DevTarget::Mac => ".kepler-dev-mac.pid",
            crate::args::DevTarget::Windows => ".kepler-dev-windows.pid",
            crate::args::DevTarget::Linux { .. } => ".kepler-dev-linux.pid",
            crate::args::DevTarget::Agent { .. } => ".kepler-dev-agent.pid",
            crate::args::DevTarget::Cloud => ".kepler-dev-cloud.pid",
        }
    } else {
        ".kepler-dev-cli.pid"
    };
    project_root.join(filename)
}

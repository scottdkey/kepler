// Build command handler
mod agent;
mod all;
mod android;
mod cloud;
mod ios;
mod linux;
mod mac;
mod tauri;
mod utils;
mod windows;

use crate::args::BuildTarget;
use crate::utils::{build_and_install, build_kepler};
use anyhow::Result;
use colored::*;
use tracing::info;

pub async fn handle_build(
    target: Option<BuildTarget>,
    release: bool,
    debug: bool,
    install: bool,
    push: bool,
) -> Result<()> {
    // Determine actual release mode:
    // - For application targets (ios, android, windows, mac, linux): default to release unless --debug is set
    // - For CLI builds: use explicit --release flag (defaults to debug)
    let is_app_target = matches!(
        target,
        Some(BuildTarget::Ios { .. })
            | Some(BuildTarget::Android { .. })
            | Some(BuildTarget::Windows { .. })
            | Some(BuildTarget::Mac { .. })
            | Some(BuildTarget::Linux { .. })
    );

    let actual_release = if is_app_target {
        // For app targets: default to release, but --debug overrides
        !debug
    } else {
        // For CLI: use explicit --release flag
        release
    };

    match target {
        None => {
            // Default: build CLI
            if install {
                info!(target: "build", command = "build", install = true, "Building and installing kepler CLI");
                build_and_install().await?;
            } else {
                info!(target: "build", command = "build", "Building kepler CLI");
                println!("{}", "Building kepler CLI...".green());
                build_kepler().await?;
                println!("{}", "✓ CLI build complete".green());
            }
        }
        Some(BuildTarget::Agent { push: target_push }) => {
            let should_push = push || target_push;
            info!(target: "build", command = "build", target = "agent", push = should_push, "Building agent Docker container");
            agent::build_agent(should_push).await?;
        }
        Some(BuildTarget::Cloud { push: target_push }) => {
            let should_push = push || target_push;
            info!(target: "build", command = "build", target = "cloud", push = should_push, "Building cloud server Docker container");
            cloud::build_cloud(should_push).await?;
        }
        Some(BuildTarget::Ios { push: target_push }) => {
            let should_push = push || target_push;
            info!(target: "build", command = "build", target = "ios", release = actual_release, push = should_push, "Building iOS app");
            ios::build_ios(actual_release, should_push).await?;
        }
        Some(BuildTarget::Windows) => {
            info!(target: "build", command = "build", target = "windows", release = actual_release, "Building Windows binaries");
            windows::build_windows(actual_release).await?;
        }
        Some(BuildTarget::Linux) => {
            info!(target: "build", command = "build", target = "linux", release = actual_release, "Building Linux binaries");
            linux::build_linux(actual_release).await?;
        }
        Some(BuildTarget::Mac { push: target_push }) => {
            let should_push = push || target_push;
            info!(target: "build", command = "build", target = "mac", release = actual_release, push = should_push, "Building macOS binaries");
            mac::build_mac(actual_release, should_push).await?;
        }
        Some(BuildTarget::Android { push: target_push }) => {
            let should_push = push || target_push;
            info!(target: "build", command = "build", target = "android", release = actual_release, push = should_push, "Building Android app");
            android::build_android(actual_release, should_push).await?;
        }
    }

    // If --release flag is set and no specific target, build all application binaries
    if release && target.is_none() {
        info!(target: "build", command = "build", release = true, "Building all application binaries");
        all::build_all_apps().await?;
    }

    Ok(())
}

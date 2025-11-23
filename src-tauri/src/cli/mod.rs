// CLI module - main entry point and command dispatch
#![cfg(feature = "cli")]

mod args;
mod commands;

// Declare modules that are in lib.rs but needed by CLI binary
// Since this is a binary, we need to declare these modules here using #[path]
#[path = "../test.rs"]
mod test;

// Declare config, services, and utils modules so the binary can access them
// These point to the same modules declared in lib.rs
#[path = "../config/mod.rs"]
pub mod config;

#[path = "../services/mod.rs"]
pub mod services;

#[path = "../utils/mod.rs"]
pub mod utils;

use anyhow::{Context, Result};
use args::Cli;
use clap::Parser;
use commands::{handle_kill, *};
use std::env;
use std::path::PathBuf;
use tracing::{debug, warn};
use utils::init_logger;
use utils::subprocess::spawn_command_subprocess;

pub fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async_main()).unwrap_or_else(|e| {
        utils::logger::print_error(&format!("Error: {}", e));
        std::process::exit(1);
    });
}

async fn async_main() -> Result<()> {
    // Initialize unified logging system
    init_logger();

    // Set up signal handling for Ctrl+C
    #[cfg(unix)]
    let mut sigint = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
        .unwrap_or_else(|_| {
            // If signal handling fails, we'll just continue without it
            // This shouldn't happen in normal operation
            std::process::exit(1);
        });

    #[cfg(windows)]
    let mut ctrl_c = tokio::signal::windows::ctrl_c().unwrap_or_else(|_| {
        std::process::exit(1);
    });

    // Load .env file if it exists
    let project_root = find_project_root()?;
    if project_root.join(".env").exists() {
        debug!(target: "kepler", path = ?project_root.join(".env"), "Loading .env file");
        dotenv::from_path(project_root.join(".env")).context("Failed to load .env file")?;
    }

    let cli = Cli::parse();
    debug!(target: "kepler", "Parsed CLI arguments");

    // Check if this is an internal subprocess call via environment variable
    let is_internal = std::env::var("KEPLER_INTERNAL").is_ok();

    // Run command with signal handling
    let command_result = async {
        if is_internal {
            // Run command directly in subprocess
            match cli.command {
                args::Commands::Build {
                    target,
                    release,
                    install,
                    push,
                } => {
                    handle_build(target, release, install, push).await?;
                }
                args::Commands::Install {
                    target,
                    server,
                    build,
                    docker,
                    no_ui,
                } => {
                    handle_install(target, server, build, docker, no_ui).await?;
                }
                args::Commands::Update {
                    target,
                    server,
                    build,
                    docker,
                } => {
                    handle_update(target, server, build, docker).await?;
                }
                args::Commands::Remove { target, server } => {
                    handle_remove(target, server).await?;
                }
                args::Commands::Test { action } => {
                    handle_test(action).await?;
                }
                args::Commands::Dev { target, cli } => {
                    // Dev command runs directly in the foreground so user can see output and attach
                    // This allows the user to see all output and interact with the process
                    handle_watch(target, cli).await?;
                }
                args::Commands::Gen { action } => {
                    handle_gen(action).await?;
                }
                args::Commands::Cleanup { server } => {
                    handle_cleanup(server).await?;
                }
                args::Commands::Setup { service } => {
                    handle_setup(service).await?;
                }
                args::Commands::Backup { service, server } => {
                    handle_backup(service, server).await?;
                }
                args::Commands::Restore {
                    service,
                    server,
                    backup_file,
                } => {
                    handle_restore(service, server, backup_file).await?;
                }
                args::Commands::Stop => {
                    handle_stop().await?;
                }
                args::Commands::Kill => {
                    handle_kill().await?;
                }
            }
        } else {
            // Run commands directly (no subprocess spawning for most commands)
            // This allows them to be killed with Ctrl+C and avoids hanging issues
            match cli.command {
                args::Commands::Dev { target, cli } => {
                    handle_watch(target, cli).await?;
                }
                args::Commands::Build {
                    target,
                    release,
                    install,
                    push,
                } => {
                    // Run build directly - no subprocess to avoid hanging issues
                    handle_build(target, release, install, push).await?;
                }
                args::Commands::Install {
                    target,
                    server,
                    build,
                    docker,
                    no_ui,
                } => {
                    // Run install directly so Ctrl+C works properly
                    handle_install(target, server, build, docker, no_ui).await?;
                }
                args::Commands::Update {
                    target,
                    server,
                    build,
                    docker,
                } => {
                    let mut args = vec![target];
                    if let Some(s) = server {
                        args.push(s);
                    }
                    if build {
                        args.push("--build".to_string());
                    }
                    if docker {
                        args.push("--docker".to_string());
                    }
                    spawn_command("update", args).await?;
                }
                args::Commands::Remove { target, server } => {
                    let mut args = vec![target];
                    if let Some(s) = server {
                        args.push(s);
                    }
                    spawn_command("remove", args).await?;
                }
                args::Commands::Test { action: _ } => {
                    // Test commands are usually quick, but spawn anyway for consistency
                    spawn_command("test", vec![]).await?;
                }
                args::Commands::Gen { action: _ } => {
                    // Gen commands can be long-running, spawn in subprocess
                    spawn_command("gen", vec![]).await?;
                }
                args::Commands::Cleanup { server } => {
                    let args = if let Some(s) = server {
                        vec![s]
                    } else {
                        vec![]
                    };
                    spawn_command("cleanup", args).await?;
                }
                args::Commands::Setup { service: _ } => {
                    spawn_command("setup", vec![]).await?;
                }
                args::Commands::Backup { service, server } => {
                    spawn_command("backup", vec![service, server]).await?;
                }
                args::Commands::Restore {
                    service,
                    server,
                    backup_file,
                } => {
                    spawn_command("restore", vec![service, server, backup_file]).await?;
                }
                args::Commands::Stop => {
                    // Stop command runs directly (quick operation, no need for subprocess)
                    handle_stop().await?;
                }
                args::Commands::Kill => {
                    // Kill command runs directly (quick operation, no need for subprocess)
                    handle_kill().await?;
                }
            }
        }
        Ok(())
    };

    // Race between command execution and signal handling
    #[cfg(unix)]
    {
        tokio::select! {
            result = command_result => {
                result
            }
            _ = sigint.recv() => {
                warn!(target: "kepler", "Received SIGINT (Ctrl+C), exiting...");
                std::process::exit(130); // Standard exit code for SIGINT
            }
        }
    }

    #[cfg(windows)]
    {
        tokio::select! {
            result = command_result => {
                result
            }
            _ = ctrl_c.recv() => {
                warn!(target: "kepler", "Received Ctrl+C, exiting...");
                std::process::exit(130); // Standard exit code for Ctrl+C
            }
        }
    }
}

/// Spawn a command in a subprocess (blocking, shows output, waits for completion)
async fn spawn_command(command_name: &str, args: Vec<String>) -> Result<()> {
    // Build command arguments - pass the actual command name, not -internal
    // The internal flag will be detected via environment variable
    let mut cmd_args = vec![command_name.to_string()];
    cmd_args.extend(args);

    let exe = std::env::current_exe().ok();

    // Use the blocking version that waits for completion and shows output
    spawn_command_subprocess(command_name, cmd_args, exe).await?;

    Ok(())
}

fn find_project_root() -> Result<PathBuf> {
    let mut current = env::current_dir()?;

    loop {
        // Look for project root indicators
        if current.join(".env.example").exists()
            || current.join("compose-files").exists()
            || (current.join("src").is_dir() && current.join("src").join("Cargo.toml").exists())
        {
            return Ok(current);
        }

        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }

    Ok(env::current_dir()?)
}

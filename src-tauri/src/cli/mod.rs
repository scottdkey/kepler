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
use commands::*;
use std::env;
use std::path::PathBuf;
use tracing::{debug, info};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

pub fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async_main()).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    });
}

async fn async_main() -> Result<()> {
    // Initialize logging
    // Check if JSON logging is requested (for log viewers)
    let json_log = env::var("KEPLER_JSON_LOG").is_ok()
        || env::var("KEPLER_LOG_FORMAT").unwrap_or_default() == "json";

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    if json_log {
        // JSON format for log viewers
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().json())
            .init();
    } else {
        // Human-readable format for terminal
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().with_target(false))
            .init();
    }

    info!(target: "kepler", "Starting deploy CLI");

    // Load .env file if it exists
    let project_root = find_project_root()?;
    if project_root.join(".env").exists() {
        debug!(target: "kepler", path = ?project_root.join(".env"), "Loading .env file");
        dotenv::from_path(project_root.join(".env")).context("Failed to load .env file")?;
    }

    let cli = Cli::parse();
    debug!(target: "kepler", "Parsed CLI arguments");

    match cli.command {
        args::Commands::Build { cli } => {
            handle_build(cli).await?;
        }
        args::Commands::Deploy => {
            handle_deploy().await?;
        }
        args::Commands::Install {
            service,
            server,
            build,
            docker,
            no_ui,
        } => {
            handle_install(service, server, build, docker, no_ui).await?;
        }
        args::Commands::Remove { server, service } => {
            handle_remove(server, service).await?;
        }
        args::Commands::Test { service } => {
            handle_test(service).await?;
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
    }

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

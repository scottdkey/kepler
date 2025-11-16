#![cfg(feature = "cli")]

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use std::env;
use std::io::Write;
use std::path::PathBuf;
use tracing::{info, debug};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, fmt};

// Declare all modules (shared with lib.rs)
mod config;
mod services;
mod utils;
mod test;

use config::Config;
use services::{TraefikService, PortainerService, KeplerService, CleanupService, CodegenService, install, uninstall, build_and_install};
use test::test_connectivity;

// Alias for backward compatibility
async fn build_johan() -> Result<()> {
    build_and_install().await
}

#[derive(Parser)]
#[command(name = "kepler")]
#[command(about = "Kepler - Homelab management tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Deploy services to servers
    Deploy {
        #[command(subcommand)]
        service: DeployCommands,
    },
    /// Test connectivity to servers
    Test,
    /// Install kepler CLI globally
    Install {
        /// Build before installing
        #[arg(long)]
        build: bool,
    },
    /// Build and install kepler CLI (shorthand for install --build)
    Build,
    /// Uninstall kepler CLI
    Uninstall,
    /// Uninstall services and cleanup (removes networks, containers, etc.)
    Cleanup {
        /// Server name or 'all' for all servers
        server: Option<String>,
    },
    /// Generate TypeScript and Rust types and clients from GraphQL schema
    Gen {
        /// Server name to introspect
        server: String,
        /// Output path for generated TypeScript types (default: src/lib/gen)
        output: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum DeployCommands {
    /// Deploy Traefik to configured server
    Traefik {
        /// Build kepler CLI before deploying
        #[arg(long)]
        build: bool,
    },
                /// Deploy Portainer host locally or to specified server
                #[command(name = "portainer-host")]
                PortainerHost {
                    /// Server name to deploy to (default: local)
                    server: Option<String>,
                    /// Build kepler CLI before deploying
                    #[arg(long)]
                    build: bool,
                },
    /// Deploy Portainer agent to specified server(s)
    #[command(name = "portainer-agent", alias = "portainer")]
    PortainerAgent {
        /// Server name or 'all' for all servers
        server: Option<String>,
        /// Build kepler CLI before deploying
        #[arg(long)]
        build: bool,
    },
    /// Deploy Kepler Tauri app to specified server
    #[command(name = "kepler-client", alias = "kepler")]
    KeplerClient {
        /// Server name to deploy to
        server: String,
        /// Build kepler CLI before deploying
        #[arg(long)]
        build: bool,
    },
    /// Deploy Kepler web server (Docker) to specified server(s) for failover
    #[command(name = "kepler-server")]
    KeplerServer {
        /// Server name or 'all' for all Unraid servers (default: all)
        server: Option<String>,
        /// Build kepler CLI before deploying
        #[arg(long)]
        build: bool,
    },
    /// Deploy all services
    All {
        /// Build kepler CLI before deploying
        #[arg(long)]
        build: bool,
    },
}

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
    let json_log = env::var("KEPLER_JSON_LOG").is_ok() || env::var("KEPLER_LOG_FORMAT").unwrap_or_default() == "json";
    
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));
    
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
        dotenv::from_path(project_root.join(".env"))
            .context("Failed to load .env file")?;
    }

    let cli = Cli::parse();
    debug!(target: "kepler", "Parsed CLI arguments");

    match cli.command {
        Commands::Install { build } => {
            info!(target: "kepler", command = "install", build, "Installing deploy CLI");
            if build {
                build_and_install().await?;
            } else {
                install().await?;
            }
            info!(target: "kepler", command = "install", "deploy CLI installation completed");
        }
        Commands::Build => {
            info!(target: "kepler", command = "build", "Building and installing deploy CLI");
            build_and_install().await?;
            info!(target: "kepler", command = "build", "deploy CLI build and installation completed");
        }
        Commands::Uninstall => {
            info!(target: "kepler", command = "uninstall", "Uninstalling deploy CLI");
            uninstall().await?;
            info!(target: "kepler", command = "uninstall", "deploy CLI uninstallation completed");
        }
        Commands::Cleanup { server } => {
            let config = Config::load()?;
            let target = server.as_deref().unwrap_or("all");
            info!(target: "kepler", command = "cleanup", target = %target, "Starting service cleanup");
            CleanupService::cleanup_services(&config, target).await?;
            info!(target: "kepler", command = "cleanup", target = %target, "Service cleanup completed");
        }
        Commands::Deploy { service } => {
            let config = Config::load()?;
            info!(target: "kepler", "Configuration loaded successfully");
            match service {
                DeployCommands::Traefik { build } => {
                    if build {
                        info!(target: "kepler", "Building deploy CLI before deployment");
                        println!("{}", "Building deploy CLI...".yellow());
                        build_johan().await?;
                        println!("{}", "✓ Build complete".green());
                        println!();
                    }
                    info!(target: "kepler", service = "traefik", "Starting Traefik deployment");
                    println!("{}", "Deploying Traefik...".green());
                    std::io::stdout().flush()?;
                    TraefikService::deploy(&config).await?;
                    info!(target: "kepler", service = "traefik", "Traefik deployment completed successfully");
                }
                DeployCommands::PortainerHost { server, build } => {
                    if build {
                        info!(target: "kepler", "Building deploy CLI before deployment");
                        println!("{}", "Building deploy CLI...".yellow());
                        build_johan().await?;
                        println!("{}", "✓ Build complete".green());
                        println!();
                    }
                    if let Some(server_name) = server {
                        info!(target: "kepler", service = "portainer-host", server = %server_name, "Starting Portainer Host deployment");
                        println!("{}", format!("Deploying Portainer Host to {}...", server_name).green());
                        PortainerService::deploy_host_to_server(&config, &server_name).await?;
                        info!(target: "kepler", service = "portainer-host", server = %server_name, "Portainer Host deployment completed");
                    } else {
                        info!(target: "kepler", service = "portainer-host", "Starting local Portainer Host deployment");
                        println!("{}", "Deploying Portainer Host locally...".green());
                        PortainerService::deploy_host_local(&config).await?;
                        info!(target: "kepler", service = "portainer-host", "Local Portainer Host deployment completed");
                    }
                }
                DeployCommands::PortainerAgent { server, build } => {
                    if build {
                        info!(target: "kepler", "Building deploy CLI before deployment");
                        println!("{}", "Building deploy CLI...".yellow());
                        build_johan().await?;
                        println!("{}", "✓ Build complete".green());
                        println!();
                    }
                    let target = server.as_deref().unwrap_or("all");
                    info!(target: "kepler", service = "portainer-agent", target = %target, "Starting Portainer Agent deployment");
                    println!("{}", format!("Deploying Portainer Agent to {}...", target).green());
                    PortainerService::deploy_agent(&config, target).await?;
                    info!(target: "kepler", service = "portainer-agent", target = %target, "Portainer Agent deployment completed");
                }
                DeployCommands::KeplerClient { server, build } => {
                    if build {
                        info!(target: "kepler", "Building deploy CLI before deployment");
                        println!("{}", "Building deploy CLI...".yellow());
                        build_johan().await?;
                        println!("{}", "✓ Build complete".green());
                        println!();
                    }
                    info!(target: "kepler", service = "kepler-client", server = %server, "Starting Kepler Client deployment");
                    println!("{}", format!("Deploying Kepler Client to {}...", server).green());
                    KeplerService::deploy_client(&config, &server).await?;
                    info!(target: "kepler", service = "kepler-client", server = %server, "Kepler Client deployment completed");
                }
                DeployCommands::KeplerServer { server, build } => {
                    if build {
                        info!(target: "kepler", "Building deploy CLI before deployment");
                        println!("{}", "Building deploy CLI...".yellow());
                        build_johan().await?;
                        println!("{}", "✓ Build complete".green());
                        println!();
                    }
                    let target = server.as_deref().unwrap_or("all");
                    info!(target: "kepler", service = "kepler-server", target = %target, "Starting Kepler Server deployment");
                    KeplerService::deploy_server(&config, target).await?;
                    info!(target: "kepler", service = "kepler-server", target = %target, "Kepler Server deployment completed");
                }
                DeployCommands::All { build } => {
                    if build {
                        info!(target: "kepler", "Building deploy CLI before deployment");
                        println!("{}", "Building deploy CLI...".yellow());
                        build_johan().await?;
                        println!("{}", "✓ Build complete".green());
                        println!();
                    }
                    info!(target: "kepler", "Starting deployment of all services");
                    println!("{}", "Deploying all services...".green());
                    PortainerService::deploy_agent(&config, "all").await?;
                    TraefikService::deploy(&config).await?;
                    info!(target: "kepler", "All services deployment completed");
                }
            }
        }
        Commands::Test => {
            let config = Config::load()?;
            info!(target: "kepler", command = "test", "Running connectivity tests");
            test_connectivity(&config).await?;
            info!(target: "kepler", command = "test", "Connectivity tests completed");
        }
        Commands::Gen { server, output } => {
            let config = Config::load()?;
            info!(target: "kepler", command = "gen", server = %server, output = ?output, "Generating types and clients");
            CodegenService::generate_all(&config, &server, output).await?;
            info!(target: "kepler", command = "gen", server = %server, "Types and clients generation completed");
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
            || (current.join("src").is_dir() && current.join("src").join("Cargo.toml").exists()) {
            return Ok(current);
        }
        
        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }
    
    Ok(env::current_dir()?)
}

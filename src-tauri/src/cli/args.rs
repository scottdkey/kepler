// CLI argument definitions
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "kepler")]
#[command(about = "Kepler - Homelab management tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Build kepler (everything or CLI only)
    Build {
        /// Build only the CLI (default: builds everything)
        #[arg(short, long)]
        cli: bool,
    },
    /// Deploy everything to all configured servers (provisions servers if needed)
    Deploy,
    /// Install a service to a specific server
    Install {
        /// Service name to install (kepler, caddy, portainer, etc.)
        service: String,
        /// Server name to install to (optional, uses default if not specified)
        server: Option<String>,
        /// Build the service before installing
        #[arg(short, long)]
        build: bool,
        /// Build and push Docker image before installing
        #[arg(short, long)]
        docker: bool,
        /// Disable UI for kepler service
        #[arg(long)]
        no_ui: bool,
    },
    /// Remove/uninstall a service from a specific server (server is required)
    Remove {
        /// Server name to remove from (required)
        server: String,
        /// Service name (optional, removes all services if not specified)
        service: Option<String>,
    },
    /// Test services (all services or a specific service)
    Test {
        /// Service name to test (portainer, cloudflare, caddy, adguard). If not specified, tests all services.
        service: Option<String>,
    },
    /// Generate code from API specs (OpenAPI/Swagger, GraphQL)
    Gen {
        #[command(subcommand)]
        action: GenCommands,
    },
    /// Uninstall services and cleanup (removes networks, containers, etc.)
    Cleanup {
        /// Server name or 'all' for all servers
        server: Option<String>,
    },
    /// Setup services (Cloudflare, Tailscale, Portainer)
    Setup {
        #[command(subcommand)]
        service: SetupCommands,
    },
    /// Backup services (Portainer, etc.)
    Backup {
        /// Service name (portainer)
        service: String,
        /// Server name where the service runs
        server: String,
    },
    /// Restore services from backup
    Restore {
        /// Service name (portainer)
        service: String,
        /// Server name where the service runs
        server: String,
        /// Backup file path (relative to backup_dir)
        backup_file: String,
    },
}

#[derive(Subcommand)]
pub enum GenCommands {
    /// Generate Rust client from OpenAPI/Swagger spec
    Openapi {
        /// URL to OpenAPI/Swagger spec (JSON or YAML)
        spec_url: String,
        /// Output directory for generated code
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Package name for generated Rust crate
        #[arg(short, long, default_value = "api_client")]
        package: String,
    },
    /// Generate Rust client from GraphQL schema
    Graphql {
        /// Server name to introspect (must be configured in kepler.yaml)
        server: String,
        /// Output file for generated Rust code
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate Rust client for Portainer CE API
    Portainer {
        /// Output directory for generated code
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate GraphQL client for Unraid server
    Unraid {
        /// Server name to introspect (must be configured in kepler.yaml)
        server: String,
        /// Output file for generated Rust code
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
pub enum SetupCommands {
    /// Setup Cloudflare API token and store in 1Password
    Cloudflare,
    /// Setup Tailscale API token and store in 1Password
    Tailscale,
    /// Setup Portainer API key (authenticate and get token)
    Portainer,
    /// Setup GitHub token for Docker registry access and store in 1Password
    #[command(name = "github")]
    GitHub,
}

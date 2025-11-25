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
    /// Build kepler (CLI by default, or specific targets)
    Build {
        /// Build target (agent, cloud, ios, windows, linux, mac, android)
        /// If not specified, builds CLI
        #[command(subcommand)]
        target: Option<BuildTarget>,
        /// Build release version (default for application targets: ios, android, windows, mac, linux)
        #[arg(short, long)]
        release: bool,
        /// Build debug version (overrides --release for application targets)
        #[arg(long)]
        debug: bool,
        /// Install the built binary to the system after building (CLI only)
        #[arg(short, long)]
        install: bool,
        /// Push build artifacts (iOS: TestFlight, Android: Play Store beta, Mac: GitHub artifacts, Docker: GitHub Container Registry)
        #[arg(long)]
        push: bool,
    },
    /// Development mode: watch for file changes and automatically rebuild and install
    Dev {
        /// Build target (ios, android, mac, windows, linux, agent, cloud, tauri)
        /// - ios/android/mac/windows: installs to simulator/emulator/app or runs tauri dev
        /// - linux: runs in Debian Docker container with desktop environment (use --arch to specify architecture)
        /// - agent: runs Docker agent (use --no-ui for API only)
        /// - cloud: runs cloud server (API-only sync hub)
        /// - tauri: runs standard Tauri dev (browser/app)
        /// If not specified, runs CLI-only dev mode (watches and rebuilds CLI, no Tauri app)
        #[command(subcommand)]
        target: Option<DevTarget>,
        /// Build only CLI (only used when a target is specified)
        #[arg(short, long)]
        cli: bool,
    },
    /// Install a service or provision a server
    /// Examples:
    ///   kepler install bel          - Provision server "bel" (install Docker, Compose, Portainer)
    ///   kepler install caddy        - Install/update Caddy on configured server
    ///   kepler install caddy bel    - Install/update Caddy on server "bel"
    Install {
        /// Target: server name (to provision) or service name (to install)
        target: String,
        /// Server name (optional, only used when target is a service name)
        server: Option<String>,
        /// Build the service before installing (for kepler service)
        #[arg(short, long)]
        build: bool,
        /// Build and push Docker image before installing
        #[arg(short, long)]
        docker: bool,
        /// Disable UI for kepler service
        #[arg(long)]
        no_ui: bool,
    },
    /// Update an existing installation
    /// Examples:
    ///   kepler update bel           - Update all services on server "bel"
    ///   kepler update caddy         - Update Caddy on configured server
    ///   kepler update caddy bel     - Update Caddy on server "bel"
    Update {
        /// Target: server name or service name
        target: String,
        /// Server name (optional, only used when target is a service name)
        server: Option<String>,
        /// Build the service before updating (for kepler service)
        #[arg(short, long)]
        build: bool,
        /// Build and push Docker image before updating
        #[arg(short, long)]
        docker: bool,
    },
    /// Remove/uninstall a service or server
    /// Examples:
    ///   kepler remove bel           - Remove all services from server "bel"
    ///   kepler remove caddy bel     - Remove Caddy from server "bel"
    Remove {
        /// Target: server name or service name
        target: String,
        /// Server name (optional, only used when target is a service name)
        server: Option<String>,
    },
    /// Test services (all services or a specific service)
    Test {
        #[command(subcommand)]
        action: Option<TestCommands>,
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
    /// Stop all running kepler processes (dev, build, etc.)
    Stop,
    /// Force kill all running kepler processes (immediate SIGKILL, use when stop doesn't work)
    Kill,
    /// Format code (JavaScript/TypeScript, Rust, or all)
    Format {
        #[command(subcommand)]
        target: Option<FormatTarget>,
        /// Check formatting without making changes
        #[arg(long)]
        check: bool,
    },
    /// Lint code (JavaScript/TypeScript, Rust, or all)
    Lint {
        #[command(subcommand)]
        target: Option<LintTarget>,
        /// Auto-fix linting issues where possible
        #[arg(long)]
        fix: bool,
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
    /// Generate Rust client for Cloudflare API
    Cloudflare {
        /// Output directory for generated code
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate Rust client for Tailscale API
    Tailscale {
        /// Output directory for generated code
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate GraphQL client for Unraid server
    Unraid {
        /// Server name to introspect (optional, uses first Unraid server from kepler.yaml if not specified)
        server: Option<String>,
        /// Output file for generated Rust code
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate Tauri commands and TypeScript SDK for exposing services to frontend
    Tauri {
        /// Output directory for generated code (default: src-tauri/src/tauri_commands)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// TypeScript output directory (default: src/lib/gen/tauri)
        #[arg(long)]
        ts_output: Option<PathBuf>,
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

#[derive(Subcommand)]
pub enum TestCommands {
    /// Test services (all services or a specific service)
    Service {
        /// Service name to test (portainer, cloudflare, caddy, adguard). If not specified, tests all services.
        #[arg(value_name = "SERVICE")]
        service: Option<String>,
    },
    /// Manage Docker stacks
    Stack {
        #[command(subcommand)]
        action: StackCommands,
    },
    /// Test Caddy connectivity and configuration
    Caddy,
}

#[derive(Subcommand)]
pub enum BuildTarget {
    /// Build Docker container with Tauri app (kepler agent)
    Agent {
        /// Push Docker image to GitHub Container Registry
        #[arg(long)]
        push: bool,
    },
    /// Build Docker container for cloud server (API-only sync hub)
    Cloud {
        /// Push Docker image to GitHub Container Registry
        #[arg(long)]
        push: bool,
    },
    /// Build iOS app
    Ios {
        /// Push to TestFlight
        #[arg(long)]
        push: bool,
    },
    /// Build Windows binaries
    Windows,
    /// Build Linux binaries
    Linux,
    /// Build macOS binaries
    Mac {
        /// Push to GitHub artifacts/releases
        #[arg(long)]
        push: bool,
    },
    /// Build Android app
    Android {
        /// Push to Play Store beta
        #[arg(long)]
        push: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum DevTarget {
    /// Run Tauri app in dev mode (browser/app)
    Tauri,
    /// Run on iOS simulator
    Ios,
    /// Run on Android emulator
    Android,
    /// Run as macOS app
    Mac,
    /// Run as Windows app
    Windows,
    /// Run as Linux app in Debian container with desktop environment
    Linux {
        /// Architecture: x86_64, aarch64, armv7, i686 (default: x86_64)
        #[arg(long, default_value = "x86_64")]
        arch: String,
    },
    /// Run Docker agent (with UI, use --no-ui for API only)
    Agent {
        /// Disable UI (API only mode)
        #[arg(long)]
        no_ui: bool,
    },
    /// Run cloud server (API-only sync hub)
    Cloud,
}

#[derive(Subcommand)]
pub enum StackCommands {
    /// List all stacks
    List {
        /// Server name where Portainer is running
        server: Option<String>,
    },
    /// Get details of a specific stack
    Get {
        /// Stack name
        name: String,
        /// Server name where Portainer is running
        server: Option<String>,
    },
    /// Start a stack (brings up containers)
    Start {
        /// Stack name
        name: String,
        /// Server name where the stack is deployed
        server: String,
    },
    /// Stop a stack (stops containers without removing them)
    Stop {
        /// Stack name
        name: String,
        /// Server name where the stack is deployed
        server: String,
    },
}

#[derive(Subcommand)]
pub enum FormatTarget {
    /// Format JavaScript/TypeScript/Svelte code
    Js,
    /// Format Rust code
    Rust,
}

#[derive(Subcommand)]
pub enum LintTarget {
    /// Lint JavaScript/TypeScript/Svelte code
    Js,
    /// Lint Rust code
    Rust,
}

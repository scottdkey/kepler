# Kepler

Automated deployment system for homelab services using GitHub Actions and the kepler CLI with environment-based configuration.

## 📦 Project Structure

```
kepler/
├── src/               # Kepler frontend (Svelte/TypeScript)
├── src-tauri/         # Kepler backend (Rust/Tauri) + CLI
├── compose-files/     # Docker Compose configurations
├── Makefile           # All build, development, and release commands
└── docs/              # Documentation
```

## 📚 Documentation

- **[Quick Start Guide](docs/QUICKSTART.md)** - Get started in 5 minutes
- **[Configuration Reference](docs/CONFIGURATION.md)** - Complete environment variable reference
- **[GitHub Actions Setup](docs/ACTIONS.md)** - CI/CD deployment configuration
- **[Tailscale DNS Setup](docs/TAILSCALE-DNS.md)** - DNS configuration for custom domains
- **[Traefik Configuration](docs/TRAEFIK.md)** - Reverse proxy and SSL setup
- **[Rust Implementation](docs/RUST.md)** - Building and developing the Rust CLI

## 🚀 Quick Start

### Installation

Install `kepler` from GitHub releases:

```bash
# Download and install kepler (macOS/Linux)
curl -fsSL https://github.com/scottdkey/kepler/releases/latest/download/kepler-x86_64-apple-darwin -o /tmp/kepler && chmod +x /tmp/kepler && /tmp/kepler install

# Or for Linux:
curl -fsSL https://github.com/scottdkey/kepler/releases/latest/download/kepler-x86_64-unknown-linux-gnu -o /tmp/kepler && chmod +x /tmp/kepler && /tmp/kepler install
```

The `kepler install` command will:
- Copy the binary to `~/bin/kepler`
- Add `~/bin` to your PATH in `~/.zshrc` or `~/.bashrc`
- Make the binary executable

After installation, restart your terminal or run `source ~/.zshrc` (or `source ~/.bashrc`).

### Development Setup

For local development:

```bash
# 1. Install dependencies
make install

# 2. Build all packages
make build

# 3. Install kepler globally (optional - allows using 'kepler' command)
make install-global

# 4. Copy and configure environment
cp .env.example .env
nano .env

# 5. Test connectivity
kepler test

# 6. Deploy all services
kepler deploy all
```

## 🎯 Key Features

- **Rust-based CLI** - Fast, compiled binary for reliable deployments
- **Tauri-based desktop app** - Cross-platform desktop application with web frontend
- **Environment-based configuration** - All settings via `.env` or GitHub variables
- **Multi-server support** - Deploy to any number of servers
- **Automatic environment detection** - Works locally and in CI/CD without flags
- **1Password integration** - Automatic secret loading from 1Password
- **Unified command interface** - Single `kepler` command for all operations

## 📖 Usage

### Installation

#### From GitHub Releases (Recommended)

Download and install the latest release:

```bash
# macOS (Apple Silicon)
curl -fsSL https://github.com/scottdkey/kepler/releases/latest/download/kepler-aarch64-apple-darwin -o /tmp/kepler && chmod +x /tmp/kepler && /tmp/kepler install

# macOS (Intel)
curl -fsSL https://github.com/scottdkey/kepler/releases/latest/download/kepler-x86_64-apple-darwin -o /tmp/kepler && chmod +x /tmp/kepler && /tmp/kepler install

# Linux
curl -fsSL https://github.com/scottdkey/kepler/releases/latest/download/kepler-x86_64-unknown-linux-gnu -o /tmp/kepler && chmod +x /tmp/kepler && /tmp/kepler install
```

After installation, restart your terminal or run:
```bash
source ~/.zshrc  # or source ~/.bashrc
```

#### From Source

Build and install from source:

```bash
# Build the binary
make build-cli

# Install globally
./src-tauri/target/release/kepler install
```

### Uninstallation

To uninstall `kepler`:

```bash
kepler uninstall
```

This will remove the binary and clean up PATH entries.

### Building

Build the CLI tool:

```bash
cd src-tauri
cargo build --release --bin kepler --features cli --no-default-features
```

Or use the Makefile:

```bash
make build-cli
```

### Commands

**Deploy Services:**
```bash
kepler deploy all                    # Deploy everything
kepler deploy traefik               # Deploy Traefik
kepler deploy portainer-agent all    # Deploy Portainer agents to all servers
kepler deploy portainer-agent maple  # Deploy to specific server
kepler deploy kepler-server maple    # Deploy Kepler server
```

**Test Connectivity:**
```bash
kepler test
```

**Generate Types:**
```bash
kepler gen <server>  # Generate TypeScript and Rust types from GraphQL schema
```

## 🔧 Configuration

All configuration is done through environment variables. See [Configuration Reference](docs/CONFIGURATION.md) for details.

Create a `.env` file in the project root:

```bash
BASE_DOMAIN=scottkey.me
SERVERS=willow,maple
TRAEFIK_SERVER=maple
TRAEFIK_ACME_EMAIL=admin@scottkey.me
SSH_USER=root
```

## 📁 Project Structure

- `src/` - Kepler frontend (TypeScript/Svelte)
- `src-tauri/` - Kepler backend (Rust/Tauri) + CLI
  - `src/` - Rust source code
  - `Cargo.toml` - Rust dependencies
- `compose-files/` - Docker Compose files for services
- `docs/` - Documentation

## 🚢 Deployment

### Local Deployment

```bash
kepler deploy all
```

### GitHub Actions

Push to `main` or `staging` branches to trigger automated deployment, or manually trigger from the GitHub Actions UI.

See [GitHub Actions Setup](docs/ACTIONS.md) for configuration details.

## 📝 Development

All development commands can be run from the repository root using `make`.

```bash
# Show all available commands
make help

# Build everything
make build

# Build specific packages
make build-cli               # Build kepler CLI (release)
make build-kepler            # Build Kepler web app
make build-kepler-docker     # Build Kepler Docker image

# Development mode
make dev-cli                 # Build kepler CLI in debug mode
make dev-kepler              # Start Kepler dev server

# Run tests
make test                    # Run all tests

# Clean build artifacts
make clean                   # Clean all build artifacts
make clean-cli               # Clean kepler CLI build artifacts
make clean-kepler            # Clean Kepler build artifacts

# Install dependencies
make install                 # Install all dependencies
make install-kepler          # Install only Kepler dependencies

# Global installation
make install-global          # Install kepler CLI globally (to ~/bin)
make uninstall               # Uninstall kepler CLI globally

# Release builds
make release                 # Build all packages for release
make release-cli             # Release kepler CLI
make release-kepler          # Release Kepler (web + Docker)
```

### Individual Package Development

You can still work directly in package directories:

```bash
# kepler CLI
cd src-tauri
cargo build --release --bin kepler --features cli --no-default-features
cargo test
cargo run --bin kepler --features cli --no-default-features -- deploy all

# Kepler Web App
cd .
npm install  # npm is only used for Kepler's dependencies
npm run build
npm run dev
```

## 🤝 Contributing

1. Make changes in the appropriate directory (`src/` for frontend, `src-tauri/` for backend/CLI)
2. Test locally
3. Submit pull request

## 📄 License

[Add your license here]

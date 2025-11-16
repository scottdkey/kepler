# Rust Implementation

The Kepler CLI tool is implemented in Rust for better performance, reliability, and cross-platform support.

## Building

### Local Development

```bash
cd src-tauri
cargo build --release --bin kepler --features cli --no-default-features
```

The binary will be at `src-tauri/target/release/kepler`.

### For GitHub Actions

The GitHub Actions workflow automatically builds the Rust binary in a separate job and uses it for deployments. No manual build step is required.

## Architecture

The Rust implementation consists of several modules:

- **`main.rs`** - CLI entry point and command routing
- **`config.rs`** - Configuration loading and validation
- **`deploy.rs`** - Deployment operations (SSH, SCP, Docker)
- **`test.rs`** - Connectivity testing
- **`dns.rs`** - DNS setup and management

## Features

- **Type-safe configuration** - Compile-time validation of environment variables
- **Async operations** - Non-blocking I/O for better performance
- **Error handling** - Comprehensive error messages with context
- **Colored output** - Terminal colors for better UX
- **Cross-platform** - Works on Linux, macOS, and Windows (with WSL)

## Using the Kepler CLI

After building, you can use the `kepler` binary directly:

- Release build: `src-tauri/target/release/kepler`
- Debug build: `src-tauri/target/debug/kepler`

Or install globally with `make install-global` to use `kepler` from anywhere.

## Development

```bash
# Run in debug mode
cd src-tauri
cargo run --bin kepler --features cli --no-default-features -- deploy all

# Run specific command
cargo run --bin kepler --features cli --no-default-features -- test

# Run with environment variables
BASE_DOMAIN=example.com SERVERS=server1 cargo run --bin kepler --features cli --no-default-features -- deploy all

# Check code quality
cargo clippy

# Format code
cargo fmt
```

## Testing

```bash
cd src-tauri
cargo test --features cli
```

## Dependencies

Key dependencies:

- **clap** - Modern CLI argument parsing
- **tokio** - Async runtime for concurrent operations
- **anyhow** - Error handling with context
- **colored** - Terminal output coloring
- **dotenv** - Environment variable loading
- **shellexpand** - Path expansion (~, $HOME, etc.)

## Performance

The Rust implementation provides:

- **Faster startup** - No shell parsing overhead
- **Better error messages** - Type-safe error handling
- **Concurrent operations** - Can test/deploy to multiple servers in parallel
- **Smaller binary** - Single executable, no external dependencies at runtime

## Direct Binary Usage

You can run the binary directly:

```bash
# Run the release binary directly
./src-tauri/target/release/kepler deploy all

# Or install globally (recommended)
make install-global
kepler deploy all
```


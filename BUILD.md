# Building the Kepler CLI

The Kepler CLI tool is written in Rust and must be compiled before use.

## Quick Build

```bash
cd src-tauri
cargo build --release --bin kepler --features cli --no-default-features
```

The binary will be at `src-tauri/target/release/kepler`.

## Global Installation (Recommended)

Install `kepler` globally to use it from anywhere:

```bash
make install-global
```

This installs `kepler` to `~/bin`. Make sure `~/bin` is in your PATH:

```bash
# Add to ~/.zshrc or ~/.bashrc
export PATH="$PATH:$HOME/bin"
```

After installation, you can use `kepler` from anywhere:

```bash
kepler deploy all
kepler test
```

## Development Build

For faster iteration during development:

```bash
cd src-tauri
cargo build --bin kepler --features cli --no-default-features
```

This creates a debug binary at `src-tauri/target/debug/kepler` (faster to compile, slower to run).

## Running Without Building

You can also run directly with `cargo run`:

```bash
cd src-tauri
cargo run --bin kepler --features cli --no-default-features -- deploy all
```

## Requirements

- Rust toolchain (install from [rustup.rs](https://rustup.rs/))
- Cargo (comes with Rust)

## GitHub Actions

The GitHub Actions workflow automatically builds the binary - no manual build step needed when deploying via CI/CD.


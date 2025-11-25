// Binary name constants for CLI and Tauri app
// These match the binary names defined in Cargo.toml

/// CLI binary name (built with `--features cli`)
pub const CLI_BINARY_NAME: &str = "kepler";

/// Tauri app binary name (built with `--features tauri-app`)
pub const APP_BINARY_NAME: &str = "kepler-app";

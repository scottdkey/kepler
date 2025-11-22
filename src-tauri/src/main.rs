// Main entry point for Tauri GUI application
// CLI is in cli.rs and built as separate binary
// Shared modules are in lib.rs

#[cfg(feature = "tauri-app")]
mod tauri_app;

#[cfg(feature = "tauri-app")]
mod db;

#[cfg(feature = "tauri-app")]
fn main() {
    tauri_app::run();
}

#[cfg(not(feature = "tauri-app"))]
fn main() {
    eprintln!("Tauri app feature not enabled. Build with --features tauri-app");
    std::process::exit(1);
}

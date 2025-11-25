// Main entry point for Tauri GUI application
// CLI is in cli.rs and built as separate binary
// Shared modules are in lib.rs

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

#[cfg(feature = "tauri-app")]
fn main() {
    kepler::tauri_app::run();
}

#[cfg(not(feature = "tauri-app"))]
fn main() {
    eprintln!("Tauri app feature not enabled. Build with --features tauri-app");
    std::process::exit(1);
}

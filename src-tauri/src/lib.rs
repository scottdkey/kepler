// Shared library code - used by both Tauri app and CLI

pub mod config;
pub mod services;
pub mod utils;

// Tauri app modules - needed in library for iOS builds
#[cfg(feature = "tauri-app")]
pub mod db;

#[cfg(feature = "tauri-app")]
pub mod tauri_app;

// Re-export commonly used types
pub use config::Config;
pub use utils::docker::ContainerManager;
pub use utils::SshClient;

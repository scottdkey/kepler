// Shared library code - used by both Tauri app and CLI

pub mod config;
pub mod services;
pub mod utils;

// Re-export commonly used types
pub use config::Config;
pub use services::unraid::ContainerManager;
pub use utils::SshClient;

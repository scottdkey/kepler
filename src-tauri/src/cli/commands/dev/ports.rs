// Port management for different dev targets
use crate::args::DevTarget;

/// Port assignments for different development targets
/// Each target gets its own port so they can run simultaneously
pub const PORT_TAURI: u16 = 1440; // Standard Tauri dev (browser/app)
pub const PORT_IOS: u16 = 1449; // iOS simulator (changed from 1441 to avoid conflicts)
pub const PORT_ANDROID: u16 = 1442; // Android emulator
pub const PORT_WINDOWS: u16 = 1443; // Windows app
pub const PORT_MACOS: u16 = 1444; // macOS app
pub const PORT_LINUX: u16 = 1445; // Linux app
pub const PORT_AGENT: u16 = 1446; // Agent (UI port)
pub const PORT_CLOUD_SERVER: u16 = 1447; // Cloud server (sync hub)
pub const PORT_CLI: u16 = 1448; // CLI dev (if needed)

/// Get the dev port for a specific target
pub fn get_dev_port(target: Option<&DevTarget>) -> u16 {
    match target {
        Some(DevTarget::Tauri) => PORT_TAURI,
        Some(DevTarget::Ios) => PORT_IOS,
        Some(DevTarget::Android) => PORT_ANDROID,
        Some(DevTarget::Mac) => PORT_MACOS,
        Some(DevTarget::Windows) => PORT_WINDOWS,
        Some(DevTarget::Linux { .. }) => PORT_LINUX,
        Some(DevTarget::Agent { .. }) => PORT_AGENT,
        Some(DevTarget::Cloud) => PORT_CLOUD_SERVER,
        None => PORT_CLI, // CLI-only dev
    }
}

/// Set port environment variables for Vite and Tauri
pub fn set_port_env(port: u16) {
    std::env::set_var("VITE_PORT", port.to_string());
    std::env::set_var("TAURI_DEV_PORT", port.to_string());
}

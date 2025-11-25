// Modular configuration system
//
// Structure:
// - types.rs: All configuration structs, enums, and types
// - loader.rs: Environment variable loading and parsing logic
// - server.rs: Server-specific configuration methods and utilities
// - mod.rs: Main Config struct implementation and public API

mod file;
mod loader;
mod server;
mod types;

use colored::Colorize;

// Re-export get_1password_field for use in other modules
pub use file::get_1password_field;

pub use file::load_from_file;
pub use loader::{load_env_vars, load_from_env};
pub use types::*;

// Configuration utility functions
use std::collections::HashMap;

/// Create a minimal/default Config for use when full config cannot be loaded
///
/// # Arguments
/// * `ssh_user` - SSH username (defaults to "root" if None)
/// * `base_domain` - Base domain (defaults to "example.com" if None)
/// * `ssh_key_path` - Optional SSH key path
/// * `compose_dir` - Compose directory (defaults to "/opt/compose")
/// * `backup_dir` - Optional backup directory
/// * `caddy_acme_email` - Optional ACME email (defaults to "admin@{base_domain}")
pub fn create_minimal_config(
    ssh_user: Option<String>,
    base_domain: Option<String>,
    ssh_key_path: Option<String>,
    compose_dir: Option<String>,
    backup_dir: Option<String>,
    caddy_acme_email: Option<String>,
    portainer_port: u16,
) -> Config {
    let base_domain = base_domain.unwrap_or_else(|| "example.com".to_string());
    let ssh_user = ssh_user.unwrap_or_else(|| "root".to_string());
    let compose_dir = compose_dir.unwrap_or_else(|| "/opt/compose".to_string());
    let caddy_acme_email = caddy_acme_email.unwrap_or_else(|| format!("admin@{}", base_domain));

    Config {
        base_email: None,
        user_email: None,
        tailscale_api_url: "https://api.tailscale.com".to_string(),
        base_domain,
        servers: vec![],
        ssh_user,
        caddy_server: None,
        caddy_acme_email,
        ssh_key_path,
        tailnet_name: None,
        tailscale_client_id: None,
        tailscale_client_secret: None,
        portainer_host: None,
        portainer_port,
        compose_dir,
        backup_dir,
        deploy_env: DeployEnv::Local,
        project_root: PathBuf::from("."),
        server_configs: HashMap::new(),
        adguard_config: AdGuardConfig::default(),
    }
}

/// Create a minimal Config with defaults, loading optional values from environment
pub fn create_minimal_config_from_env(
    ssh_user: Option<String>,
    base_domain: Option<String>,
) -> Config {
    use std::env;

    let base_domain = base_domain
        .or_else(|| env::var("BASE_DOMAIN").ok())
        .unwrap_or_else(|| "example.com".to_string());

    let ssh_user = ssh_user
        .or_else(|| env::var("SSH_USER").ok())
        .unwrap_or_else(|| "root".to_string());

    let caddy_acme_email = env::var("ACME_EMAIL")
        .ok()
        .or_else(|| get_1password_field("ACME_EMAIL"))
        .unwrap_or_else(|| format!("admin@{}", base_domain));

    let ssh_key_path = env::var("SSH_KEY_PATH")
        .ok()
        .or_else(|| get_1password_field("SSH_KEY_PATH"))
        .map(|s| {
            shellexpand::full(&s)
                .map(|s| s.to_string())
                .unwrap_or_else(|_| s)
        });

    let compose_dir = env::var("COMPOSE_DIR").unwrap_or_else(|_| "/opt/compose".to_string());

    let backup_dir = env::var("BACKUP_DIR")
        .ok()
        .or_else(|| get_1password_field("BACKUP_DIR"));

    let portainer_port = env::var("PORTAINER_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(9000);

    create_minimal_config(
        Some(ssh_user),
        Some(base_domain),
        ssh_key_path,
        Some(compose_dir),
        backup_dir,
        Some(caddy_acme_email),
        portainer_port,
    )
}

use anyhow::Result;
use std::env;
use std::path::PathBuf;

impl Config {
    /// Load configuration from file or environment variables
    /// This is the main entry point for loading configuration
    ///
    /// Priority:
    /// 1. Try to load from Cargo.toml (package.metadata.kepler) - works for iOS/mobile
    /// 2. Fall back to environment variables (legacy mode)
    /// 3. For mobile builds, use minimal config if all else fails
    pub fn load() -> Result<Self> {
        // For mobile builds, try to load from bundled Cargo.toml first
        #[cfg(mobile)]
        {
            // On mobile, try to find Cargo.toml relative to the app bundle
            if let Ok(bundle_path) = std::env::var("TAURI_BUNDLE_RESOURCES_DIR") {
                let cargo_toml_path = std::path::PathBuf::from(&bundle_path).join("Cargo.toml");
                if cargo_toml_path.exists() {
                    if let Ok(file_config) =
                        crate::config::file::load_from_cargo_toml(&cargo_toml_path)
                    {
                        return crate::config::file::convert_file_config_to_config(file_config);
                    }
                }
            }

            // Also try current directory (for dev builds)
            if let Ok(current_dir) = std::env::current_dir() {
                let cargo_toml_path = current_dir.join("src-tauri").join("Cargo.toml");
                if cargo_toml_path.exists() {
                    if let Ok(file_config) =
                        crate::config::file::load_from_cargo_toml(&cargo_toml_path)
                    {
                        return crate::config::file::convert_file_config_to_config(file_config);
                    }
                }
            }
        }

        // Try to load from Cargo.toml first
        match load_from_file() {
            Ok(config) => {
                // Still load env vars for sensitive overrides (tokens, passwords, etc.)
                load_env_vars().ok(); // Don't fail if env vars can't be loaded
                return Ok(config);
            }
            Err(e) => {
                // If Cargo.toml doesn't exist or doesn't have config, fall back to environment variables
                if e.to_string().contains("not found")
                    || e.to_string().contains("section not found")
                {
                    #[cfg(not(mobile))]
                    {
                        eprintln!(
                            "{}",
                            "Cargo.toml [package.metadata.kepler] not found, falling back to environment variables".yellow()
                        );
                    }
                } else {
                    // Other error (parse error, etc.) - fail
                    return Err(e);
                }
            }
        }

        // Fall back to environment variable loading (legacy mode)
        // For mobile, if env loading fails, use minimal config
        #[cfg(mobile)]
        {
            match load_env_vars() {
                Ok(_) => {
                    match load_from_env() {
                        Ok(config) => return Ok(config),
                        Err(_) => {
                            // Use minimal config for mobile if env loading fails
                            return Ok(create_minimal_config(
                                None, None, None, None, None, None, 9000,
                            ));
                        }
                    }
                }
                Err(_) => {
                    // Use minimal config for mobile if env loading fails
                    return Ok(create_minimal_config(
                        None, None, None, None, None, None, 9000,
                    ));
                }
            }
        }

        #[cfg(not(mobile))]
        {
            load_env_vars()?;
            load_from_env()
        }
    }
}

/// Fallback method to find project root
pub(crate) fn find_project_root_fallback() -> Result<PathBuf> {
    let mut current = env::current_dir()?;

    loop {
        // Look for project root indicators (monorepo structure)
        if current.join(".env.example").exists()
            || current.join("compose-files").exists()
            || (current.join("packages").is_dir()
                && current.join("packages").join("kepler").exists())
        {
            return Ok(current);
        }

        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }

    Ok(env::current_dir()?)
}

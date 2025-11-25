// File-based configuration loader
use crate::config::find_project_root_fallback;
use crate::config::types::*;
use anyhow::{Context, Result};
use colored::Colorize;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::path::PathBuf;
use std::process::Command;

/// Cargo.toml structure for parsing metadata
#[derive(Debug, Deserialize)]
struct CargoToml {
    #[serde(default)]
    package: Option<CargoPackage>,
}

#[derive(Debug, Deserialize)]
struct CargoPackage {
    #[serde(default)]
    metadata: Option<CargoMetadata>,
}

#[derive(Debug, Deserialize)]
struct CargoMetadata {
    #[serde(default)]
    kepler: Option<FileConfig>,
}

/// Load configuration from Cargo.toml
pub(crate) fn load_from_cargo_toml(cargo_toml_path: &PathBuf) -> Result<FileConfig> {
    let file_content = std::fs::read_to_string(cargo_toml_path)
        .with_context(|| format!("Failed to read Cargo.toml: {}", cargo_toml_path.display()))?;

    let cargo_toml: CargoToml = toml::from_str(&file_content)
        .with_context(|| format!("Failed to parse Cargo.toml: {}", cargo_toml_path.display()))?;

    // Debug: check what we actually parsed
    if cargo_toml.package.is_none() {
        anyhow::bail!("No [package] section found in Cargo.toml");
    }

    let package = cargo_toml.package.unwrap();
    if package.metadata.is_none() {
        anyhow::bail!("No [package.metadata] section found in Cargo.toml");
    }

    let metadata = package.metadata.unwrap();
    if metadata.kepler.is_none() {
        anyhow::bail!("No [package.metadata.kepler] section found in Cargo.toml");
    }

    Ok(metadata.kepler.unwrap())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileConfig {
    #[serde(default = "default_base_domain")]
    pub base_domain: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_email: Option<String>,
    #[serde(default)]
    pub ssh: FileSshConfig,
    #[serde(default)]
    pub caddy: FileCaddyConfig,
    #[serde(default)]
    pub tailscale: FileTailscaleConfig,
    #[serde(default)]
    pub portainer: FilePortainerConfig,
    #[serde(default = "default_compose_dir")]
    pub compose_dir: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backup_dir: Option<String>,
    #[serde(default)]
    pub adguard: FileAdGuardConfig,
    #[serde(default)]
    pub servers: Vec<FileServerConfig>,
}

fn default_compose_dir() -> String {
    "/opt/compose".to_string()
}

fn default_base_domain() -> String {
    // Will be overridden by BASE_DOMAIN environment variable if set
    "example.com".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileSshConfig {
    #[serde(
        default = "default_ssh_user",
        skip_serializing_if = "is_default_ssh_user"
    )]
    pub user: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_path: Option<String>,
}

fn is_default_ssh_user(s: &String) -> bool {
    s == "root"
}

fn default_ssh_user() -> String {
    "root".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileCaddyConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    #[serde(
        default = "default_acme_email",
        skip_serializing_if = "is_empty_string"
    )]
    pub acme_email: String,
}

fn is_empty_string(s: &String) -> bool {
    s.is_empty()
}

fn default_acme_email() -> String {
    // This default is only used if acme_email is empty in YAML
    // It will be replaced with admin@{base_domain} during processing
    "admin@example.com".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTailscaleConfig {
    #[serde(
        default = "default_tailscale_api_url",
        skip_serializing_if = "is_default_tailscale_api_url"
    )]
    pub api_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
}

fn default_tailscale_api_url() -> String {
    "https://api.tailscale.com".to_string()
}

fn is_default_tailscale_api_url(s: &String) -> bool {
    s == "https://api.tailscale.com"
}

impl Default for FileTailscaleConfig {
    fn default() -> Self {
        Self {
            api_url: default_tailscale_api_url(),
            tailnet_name: None,
            client_id: None,
            client_secret: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePortainerConfig {
    pub host: Option<String>,
    #[serde(
        default = "default_portainer_port",
        skip_serializing_if = "is_default_portainer_port"
    )]
    pub port: u16,
}

fn default_portainer_port() -> u16 {
    9000
}

fn is_default_portainer_port(p: &u16) -> bool {
    *p == 9000
}

impl Default for FilePortainerConfig {
    fn default() -> Self {
        Self {
            host: None,
            port: default_portainer_port(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileAdGuardConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(
        default = "default_adguard_network_str",
        skip_serializing_if = "is_default_network"
    )]
    pub network: String,
    #[serde(default = "default_true", skip_serializing_if = "is_default_true")]
    pub auto_detect: bool,
}

fn is_default_network(s: &String) -> bool {
    s == "auto"
}

fn is_default_true(b: &bool) -> bool {
    *b
}

fn default_adguard_network_str() -> String {
    "auto".to_string()
}

fn default_true() -> bool {
    true
}

/// Get a specific field value from 1Password
/// Returns None if 1Password is not available, not signed in, or field doesn't exist
pub fn get_1password_field(field_name: &str) -> Option<String> {
    // Check if op CLI is available
    if Command::new("op").arg("--version").output().is_err() {
        return None;
    }

    // Check if signed in
    if Command::new("op").arg("whoami").output().is_err() {
        return None;
    }

    // Determine 1Password item name
    // Priority: OP_ITEM env var > default paths
    // Note: 1Password CLI doesn't support account-prefixed paths (e.g., ACCOUNT/vault/item)
    // Use vault/item format or item UUID/name directly
    let op_item = env::var("OP_ITEM")
        .map(|item| {
            // If OP_ITEM is set, check if it has an account ID prefix (which won't work)
            // Account IDs are typically 26 characters long (e.g., KEQJCIJ2BJAVJGWNR26FEJBYAE)
            let first_part = item.split('/').next().unwrap_or("");
            let looks_like_account_id = first_part.len() >= 20
                && first_part.chars().all(|c| c.is_alphanumeric())
                && item.contains('/');

            if looks_like_account_id {
                // Has account ID prefix - remove it (1Password CLI doesn't support this format)
                // Extract everything after the first /
                item.splitn(2, '/').nth(1).unwrap_or(&item).to_string()
            } else {
                // No account prefix, use as-is (vault/item or UUID/name format)
                item
            }
        })
        .unwrap_or_else(|_| {
            // OP_ITEM not set, use default path (vault/item format, no account prefix)
            "automations/homelab-env".to_string()
        });

    // Get item from 1Password
    // Handle vault/item format by splitting and using --vault flag
    let (vault, item_name) = if op_item.contains('/') {
        let parts: Vec<&str> = op_item.splitn(2, '/').collect();
        (Some(parts[0]), parts[1])
    } else {
        (None, op_item.as_str())
    };

    let mut cmd = Command::new("op");
    cmd.arg("item")
        .arg("get")
        .arg(item_name)
        .arg("--format")
        .arg("json");
    if let Some(v) = vault {
        cmd.arg("--vault").arg(v);
    }

    let output = match cmd.output() {
        Ok(o) if o.status.success() => o,
        _ => return None,
    };

    // Parse JSON
    let item_json: serde_json::Value = match serde_json::from_slice(&output.stdout) {
        Ok(j) => j,
        Err(_) => return None,
    };

    // Search for field in top-level fields
    if let Some(fields) = item_json.get("fields").and_then(|f| f.as_array()) {
        for field in fields {
            if let Some(label) = field.get("label").and_then(|l| l.as_str()) {
                if label == field_name {
                    if let Some(value_obj) = field.get("value") {
                        let value = if let Some(value_str) = value_obj.as_str() {
                            value_str.trim().to_string()
                        } else if let Some(value_obj) = value_obj.as_object() {
                            value_obj
                                .get("value")
                                .and_then(|v| v.as_str())
                                .map(|s| s.trim().to_string())
                                .unwrap_or_default()
                        } else {
                            continue;
                        };

                        if !value.is_empty() {
                            return Some(value);
                        }
                    }
                }
            }
        }
    }

    // Search in sections
    if let Some(sections) = item_json.get("sections").and_then(|s| s.as_array()) {
        for section in sections {
            if let Some(section_fields) = section.get("fields").and_then(|f| f.as_array()) {
                for field in section_fields {
                    if let Some(label) = field.get("label").and_then(|l| l.as_str()) {
                        if label == field_name {
                            if let Some(value_obj) = field.get("value") {
                                let value = if let Some(value_str) = value_obj.as_str() {
                                    value_str.trim().to_string()
                                } else if let Some(value_obj) = value_obj.as_object() {
                                    value_obj
                                        .get("value")
                                        .and_then(|v| v.as_str())
                                        .map(|s| s.trim().to_string())
                                        .unwrap_or_default()
                                } else {
                                    continue;
                                };

                                if !value.is_empty() {
                                    return Some(value);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    None
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileServerConfig {
    pub name: String,
    #[serde(default = "default_server_type_str")]
    pub r#type: String,
    pub local_ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailscale_ip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssh: Option<FileServerSshConfig>,
    #[serde(default)]
    pub docker: FileDockerConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unraid: Option<FileUnraidConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxmox: Option<FileProxmoxConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opnsense: Option<FileOpnsenseConfig>,
    // Ignore unknown fields (like network, auto_detect, useTLS, adguard in server entries)
    // These are allowed but ignored - they may be present in YAML for documentation
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_detect: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(rename = "useTLS")]
    pub use_tls: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adguard: Option<bool>,
}

fn default_server_type_str() -> String {
    "regular".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileServerSshConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileDockerConfig {
    #[serde(default = "default_docker_port")]
    pub api_port: u16,
    #[serde(default)]
    pub use_tls: bool,
}

fn default_docker_port() -> u16 {
    2375
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileUnraidConfig {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graphql_auth_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileProxmoxConfig {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileOpnsenseConfig {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_https: Option<bool>,
}

/// Load configuration from Cargo.toml (package.metadata.kepler) only
pub fn load_from_file() -> Result<Config> {
    let project_root = find_project_root_fallback()?;

    // Load from Cargo.toml only
    let cargo_toml_path = project_root.join("src-tauri").join("Cargo.toml");
    if !cargo_toml_path.exists() {
        anyhow::bail!(
            "Cargo.toml not found at {}. Please ensure you're in the project root.",
            cargo_toml_path.display()
        );
    }

    let file_config = load_from_cargo_toml(&cargo_toml_path)?;

    eprintln!("{}", "✓ Loaded configuration from Cargo.toml".green());

    // Convert FileConfig to Config (shared logic)
    convert_file_config_to_config(file_config)
}

/// Convert FileConfig to Config (shared logic for both TOML and YAML)
pub(crate) fn convert_file_config_to_config(file_config: FileConfig) -> Result<Config> {
    // Load environment variables first (for sensitive overrides)
    crate::config::load_env_vars().ok(); // Don't fail if env vars can't be loaded

    // Get base_domain from env var first, then fall back to config file
    let base_domain = env::var("BASE_DOMAIN")
        .ok()
        .unwrap_or_else(|| file_config.base_domain.clone());

    // Get SSH config (env var takes priority)
    let ssh_user = env::var("SSH_USER")
        .ok()
        .unwrap_or_else(|| file_config.ssh.user.clone());

    let ssh_key_path = env::var("SSH_KEY_PATH")
        .ok()
        .or_else(|| file_config.ssh.key_path.clone())
        .map(|s| {
            shellexpand::full(&s)
                .map(|s| s.to_string())
                .unwrap_or_else(|_| s)
        });

    // Get Caddy config (env var takes priority)
    let caddy_server = env::var("CADDY_SERVER")
        .ok()
        .or_else(|| file_config.caddy.server.clone());

    let caddy_acme_email = env::var("CADDY_ACME_EMAIL")
        .or_else(|_| env::var("ACME_EMAIL"))
        .ok()
        .unwrap_or_else(|| file_config.caddy.acme_email.clone());

    // Get Tailscale config (env var takes priority)
    let tailnet_name = env::var("TAILNET_NAME")
        .or_else(|_| env::var("TAILSCALE_TAILNET"))
        .ok()
        .or_else(|| file_config.tailscale.tailnet_name.clone());

    // Get Portainer config (env var takes priority)
    let portainer_host = env::var("PORTAINER_HOST")
        .ok()
        .or_else(|| file_config.portainer.host.clone());

    // Get AdGuard config (env var takes priority)
    let adguard_host = env::var("ADGUARD_HOST")
        .ok()
        .or_else(|| file_config.adguard.host.clone());

    let adguard_local_ip = env::var("ADGUARD_LOCAL_IP")
        .ok()
        .or_else(|| file_config.adguard.local_ip.clone());

    // Build servers list from environment variables or config file
    // Environment variable format: KEPLER_SERVERS=server1,server2,server3
    let servers: Vec<String> = if let Ok(servers_str) = env::var("KEPLER_SERVERS") {
        servers_str
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        // Fall back to config file servers
        file_config.servers.iter().map(|s| s.name.clone()).collect()
    };

    // Allow empty servers for commands that don't need them (e.g., code generation)
    // Servers will be validated when actually needed by deployment/management commands

    let project_root = find_project_root_fallback()?;

    // Validate Caddy server
    if let Some(ref caddy) = caddy_server {
        if !servers.contains(caddy) {
            eprintln!(
                "{}",
                format!("Warning: Caddy server ({}) is not in servers list", caddy).yellow()
            );
        }
    }

    // Get ACME email (with variable substitution and domain fallback)
    // Priority: 1. Explicit caddy.acme_email (if not default), 2. base_email, 3. user_email, 4. admin@{base_domain}
    let default_acme_email = format!("admin@{}", base_domain);
    let caddy_acme_email_raw = caddy_acme_email
        .replace("${base_domain}", &base_domain)
        .replace("$base_domain", &base_domain);

    // If acme_email is empty or is the default pattern, prefer base_email or user_email
    let caddy_acme_email_final =
        if caddy_acme_email_raw.is_empty() || caddy_acme_email_raw == default_acme_email {
            // Prefer base_email, then user_email, then default
            file_config
                .base_email
                .clone()
                .or_else(|| file_config.user_email.clone())
                .unwrap_or(default_acme_email)
        } else {
            caddy_acme_email_raw
        };

    let caddy_acme_email = if caddy_acme_email_final.contains('@') {
        caddy_acme_email_final
    } else {
        // If it's just a username, use base_email or user_email domain if available
        let domain = file_config
            .base_email
            .as_ref()
            .and_then(|e| e.split('@').nth(1))
            .or_else(|| {
                file_config
                    .user_email
                    .as_ref()
                    .and_then(|e| e.split('@').nth(1))
            })
            .unwrap_or(&base_domain);
        format!("{}@{}", caddy_acme_email_final, domain)
    };

    // Get Tailscale API URL (from config or env var, default to https://api.tailscale.com)
    let tailscale_api_url = if file_config.tailscale.api_url.is_empty()
        || file_config.tailscale.api_url == "https://api.tailscale.com"
    {
        env::var("TAILSCALE_API_URL").unwrap_or_else(|_| "https://api.tailscale.com".to_string())
    } else {
        file_config.tailscale.api_url.clone()
    };

    // Get Tailscale OAuth credentials (from config, 1Password, or env vars)
    let tailscale_client_id = file_config
        .tailscale
        .client_id
        .filter(|s| !s.is_empty())
        .or_else(|| env::var("TAILSCALE_CLIENT_ID").ok())
        .or_else(|| get_1password_field("TAILSCALE_CLIENT_ID"));

    let tailscale_client_secret = file_config
        .tailscale
        .client_secret
        .filter(|s| !s.is_empty())
        .or_else(|| env::var("TAILSCALE_CLIENT_SECRET").ok())
        .or_else(|| get_1password_field("TAILSCALE_CLIENT_SECRET"));

    // Get Portainer port (from config file, env vars don't override port)
    let portainer_port = file_config.portainer.port;

    // Get deploy environment
    let deploy_env = if env::var("CI").is_ok() || env::var("GITHUB_ACTIONS").is_ok() {
        DeployEnv::Ci
    } else {
        DeployEnv::Local
    };

    // Build server configs
    let mut server_configs = HashMap::new();
    for file_server in &file_config.servers {
        // Determine server type
        let server_type = match file_server.r#type.to_lowercase().as_str() {
            "unraid" => ServerType::Unraid,
            "proxmox" => ServerType::Proxmox,
            _ => ServerType::Regular,
        };

        // Get server-specific SSH config (inherit from global if not set)
        let server_ssh_user = file_server
            .ssh
            .as_ref()
            .and_then(|s| s.user.clone())
            .unwrap_or_else(|| file_config.ssh.user.clone());

        // SSH key path: use server-specific if set and not empty, otherwise inherit from global
        let server_ssh_key = file_server
            .ssh
            .as_ref()
            .and_then(|s| s.key_path.clone())
            .filter(|k| !k.is_empty())
            .or_else(|| ssh_key_path.clone())
            .or_else(|| {
                env::var(&format!("{}_SSH_KEY_PATH", file_server.name.to_uppercase())).ok()
            });

        // Get Unraid config if applicable
        let unraid_config = if matches!(server_type, ServerType::Unraid) {
            let unraid_url = file_server
                .unraid
                .as_ref()
                .map(|u| u.url.clone())
                .unwrap_or_else(|| {
                    if let Some(ref ip) = file_server.local_ip {
                        format!("http://{}", ip)
                    } else {
                        format!("http://{}.{}", file_server.name, base_domain)
                    }
                });

            // Get token from file config, environment variable, or 1Password
            let graphql_token = file_server
                .unraid
                .as_ref()
                .and_then(|u| u.graphql_auth_token.clone())
                .filter(|t| !t.is_empty())
                .or_else(|| {
                    env::var(&format!("{}_UNRAID_TOKEN", file_server.name.to_uppercase())).ok()
                })
                .or_else(|| {
                    // Try 1Password if YAML value was empty and env var not set
                    get_1password_field(&format!(
                        "{}_UNRAID_TOKEN",
                        file_server.name.to_uppercase()
                    ))
                });

            Some(UnraidConfig {
                url: unraid_url,
                graphql_auth_token: graphql_token,
            })
        } else {
            None
        };

        // Get Proxmox config if applicable
        let proxmox_config = if matches!(server_type, ServerType::Proxmox) {
            let proxmox_url = file_server
                .proxmox
                .as_ref()
                .map(|p| p.url.clone())
                .unwrap_or_else(|| {
                    if let Some(ref ip) = file_server.local_ip {
                        format!("https://{}:8006", ip)
                    } else {
                        format!("https://{}.{}:8006", file_server.name, base_domain)
                    }
                });

            // Get credentials from file config, environment variables, or 1Password
            let username = file_server
                .proxmox
                .as_ref()
                .and_then(|p| p.username.clone())
                .filter(|u| !u.is_empty())
                .or_else(|| {
                    env::var(&format!(
                        "{}_PROXMOX_USERNAME",
                        file_server.name.to_uppercase()
                    ))
                    .ok()
                })
                .or_else(|| {
                    get_1password_field(&format!(
                        "{}_PROXMOX_USERNAME",
                        file_server.name.to_uppercase()
                    ))
                });

            let password = file_server
                .proxmox
                .as_ref()
                .and_then(|p| p.password.clone())
                .filter(|p| !p.is_empty())
                .or_else(|| {
                    env::var(&format!(
                        "{}_PROXMOX_PASSWORD",
                        file_server.name.to_uppercase()
                    ))
                    .ok()
                })
                .or_else(|| {
                    get_1password_field(&format!(
                        "{}_PROXMOX_PASSWORD",
                        file_server.name.to_uppercase()
                    ))
                });

            let api_token = file_server
                .proxmox
                .as_ref()
                .and_then(|p| p.api_token.clone())
                .filter(|t| !t.is_empty())
                .or_else(|| {
                    env::var(&format!(
                        "{}_PROXMOX_API_TOKEN",
                        file_server.name.to_uppercase()
                    ))
                    .ok()
                })
                .or_else(|| {
                    get_1password_field(&format!(
                        "{}_PROXMOX_API_TOKEN",
                        file_server.name.to_uppercase()
                    ))
                });

            Some(ProxmoxConfig {
                url: proxmox_url,
                username,
                password,
                api_token,
            })
        } else {
            None
        };

        // Load OPNsense config if present
        let opnsense_config = if let Some(file_opnsense) = &file_server.opnsense {
            let opnsense_url = file_opnsense.url.clone();
            Some(OpnsenseConfig {
                url: opnsense_url,
                port: file_opnsense.port,
                use_https: file_opnsense.use_https,
            })
        } else {
            None
        };

        let server_config = ServerConfig {
            name: file_server.name.clone(),
            server_type,
            local_ip: file_server.local_ip.clone(),
            tailscale_ip: file_server.tailscale_ip.clone(),
            ssh: SshConfig {
                user: Some(server_ssh_user),
                key_path: server_ssh_key,
            },
            unraid: unraid_config,
            proxmox: proxmox_config,
            opnsense: opnsense_config,
            docker: DockerConfig {
                api_port: file_server.docker.api_port,
                use_tls: file_server.docker.use_tls,
            },
        };
        server_configs.insert(file_server.name.clone(), server_config);
    }

    // Get AdGuard config (with env var overrides)
    let adguard_network_str = env::var("ADGUARD_NETWORK")
        .ok()
        .unwrap_or_else(|| file_config.adguard.network.clone());

    let adguard_network = match adguard_network_str.to_lowercase().as_str() {
        "local" => AdGuardNetwork::Local,
        "tailnet" => AdGuardNetwork::Tailnet,
        _ => AdGuardNetwork::Auto,
    };

    let adguard_config = AdGuardConfig {
        host: adguard_host,
        local_ip: adguard_local_ip,
        username: file_config
            .adguard
            .username
            .filter(|u| !u.is_empty())
            .or_else(|| env::var("ADGUARD_USERNAME").ok())
            .or_else(|| get_1password_field("ADGUARD_USERNAME")),
        password: file_config
            .adguard
            .password
            .filter(|p| !p.is_empty())
            .or_else(|| env::var("ADGUARD_PASSWORD").ok())
            .or_else(|| get_1password_field("ADGUARD_PASSWORD")),
        network: adguard_network,
        auto_detect: file_config.adguard.auto_detect,
    };

    let config = Config {
        base_domain,
        servers,
        base_email: file_config.base_email,
        user_email: file_config.user_email,
        ssh_user,
        caddy_server,
        caddy_acme_email,
        ssh_key_path,
        tailscale_api_url,
        tailnet_name,
        tailscale_client_id,
        tailscale_client_secret,
        portainer_host,
        portainer_port,
        compose_dir: file_config.compose_dir,
        backup_dir: file_config.backup_dir,
        deploy_env,
        project_root,
        server_configs,
        adguard_config,
    };

    Ok(config)
}

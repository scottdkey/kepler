use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

// Server configuration types

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub name: String,
    #[serde(default = "default_server_type")]
    pub server_type: ServerType,
    pub local_ip: Option<String>,
    #[serde(default)]
    pub tailscale_ip: Option<String>,
    #[serde(default)]
    pub ssh: SshConfig,
    #[serde(default)]
    pub unraid: Option<UnraidConfig>,
    #[serde(default)]
    pub proxmox: Option<ProxmoxConfig>,
    #[serde(default)]
    pub opnsense: Option<OpnsenseConfig>,
    #[serde(default)]
    pub docker: DockerConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServerType {
    Unraid,
    Regular,
    Proxmox,
    OPNsense,
}

fn default_server_type() -> ServerType {
    ServerType::Regular
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SshConfig {
    pub user: Option<String>,
    pub key_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnraidConfig {
    pub url: String,
    pub graphql_auth_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxmoxConfig {
    pub url: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub api_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpnsenseConfig {
    pub url: String,
    pub port: Option<u16>,
    pub use_https: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DockerConfig {
    #[serde(default = "default_docker_port")]
    pub api_port: u16,
    #[serde(default)]
    pub use_tls: bool,
}

fn default_docker_port() -> u16 {
    2375
}

// AdGuard configuration types

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdGuardConfig {
    pub host: Option<String>,
    pub local_ip: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    #[serde(default = "default_adguard_network")]
    pub network: AdGuardNetwork,
    #[serde(default = "default_true")]
    pub auto_detect: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AdGuardNetwork {
    #[default]
    Auto,
    Local,
    Tailnet,
}

fn default_adguard_network() -> AdGuardNetwork {
    AdGuardNetwork::Auto
}

fn default_true() -> bool {
    true
}

// Main Config struct

#[derive(Debug, Clone)]
pub struct Config {
    pub base_domain: String,
    pub base_email: Option<String>,
    pub user_email: Option<String>,
    pub servers: Vec<String>,
    pub ssh_user: String,
    pub caddy_server: Option<String>,
    pub caddy_acme_email: String,
    pub ssh_key_path: Option<String>,
    pub tailscale_api_url: String,
    pub tailnet_name: Option<String>,
    pub tailscale_client_id: Option<String>,
    pub tailscale_client_secret: Option<String>,
    pub portainer_host: Option<String>,
    pub portainer_port: u16,
    pub compose_dir: String,
    pub backup_dir: Option<String>,
    pub deploy_env: DeployEnv,
    pub project_root: PathBuf,
    pub server_configs: HashMap<String, ServerConfig>,
    pub adguard_config: AdGuardConfig,
}

// Deployment environment

#[derive(Debug, Clone, Copy)]
pub enum DeployEnv {
    Local,
    Ci,
}

impl std::fmt::Display for DeployEnv {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeployEnv::Local => write!(f, "local"),
            DeployEnv::Ci => write!(f, "ci"),
        }
    }
}

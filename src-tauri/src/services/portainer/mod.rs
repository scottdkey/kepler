pub mod api;
pub mod deploy;
#[cfg(feature = "portainer-api")]
pub mod generated;
pub mod kepler;
pub mod setup;
pub mod test;
pub mod utils;

// Re-export generated API for convenience
#[cfg(feature = "portainer-api")]
pub use generated::{apis, models};

use crate::config::Config;
use anyhow::Result;

/// Service for deploying and managing Portainer
pub struct PortainerService;

impl PortainerService {
    /// Get Portainer URL from PORTAINER_SERVER env var
    /// Constructs URL from server config (http://<SERVER_LOCAL_IP>:9000)
    pub fn get_portainer_url(config: &Config) -> Result<String> {
        utils::get_portainer_url(config)
    }

    /// Deploy Portainer (host and agents)
    /// - If server is Some: deploy host and agent to that server
    /// - If server is None: deploy host to PORTAINER_SERVER (from env), agents to all servers
    pub async fn deploy_portainer(config: &Config, server: Option<&str>) -> Result<()> {
        deploy::deploy_portainer(config, server).await
    }

    /// Deploy Portainer agent to specified server(s)
    pub async fn deploy_agent(config: &Config, target: &str) -> Result<()> {
        deploy::deploy_agent(config, target).await
    }

    /// Deploy Portainer host to a specific server
    pub async fn deploy_host_to_server(config: &Config, server_name: &str) -> Result<()> {
        deploy::deploy_host_to_server(config, server_name).await
    }

    /// Build and push Docker image to GitHub Container Registry
    pub async fn build_and_push_docker_image(_config: &Config) -> Result<()> {
        crate::utils::docker::build_and_push_docker_image().await?;
        Ok(())
    }

    /// Setup GitHub token for Docker registry access
    pub async fn setup_github_token() -> Result<()> {
        setup::setup_github_token().await
    }

    /// Deploy kepler app to servers via Portainer API
    pub async fn deploy_kepler_via_portainer(
        config: &Config,
        target: &str,
        ui_enabled: bool,
    ) -> Result<()> {
        kepler::deploy_kepler_via_portainer(config, target, ui_enabled).await
    }

    /// Setup Portainer API key by authenticating and storing in 1Password
    pub async fn setup_api_key() -> Result<()> {
        setup::setup_api_key().await
    }

    /// Test Portainer API connectivity and operations
    pub async fn test_api_operations(config: &Config) -> Result<()> {
        test::test_api_operations(config).await
    }
}

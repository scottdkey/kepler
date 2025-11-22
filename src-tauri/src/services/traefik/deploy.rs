// Traefik deployment via Portainer API or SSH
use crate::config::Config;
use crate::services::traefik::config::get_traefik_ip;
use crate::utils::docker::{deploy_stack, DeployOptions};
use anyhow::Result;
use std::path::PathBuf;

/// Deploy Traefik to server via Portainer API (or SSH if Portainer unavailable)
///
/// This function uses the generic docker deployment utilities which automatically
/// determine the best deployment method (Portainer API or SSH).
pub async fn deploy_via_portainer(config: &Config, server_name: &str) -> Result<()> {
    // Use the generic docker deployment function
    let traefik_ip = get_traefik_ip(config, server_name)?;

    let options = DeployOptions {
        stack_name: "traefik".to_string(),
        compose_file: PathBuf::from("compose-files/traefik-compose.yaml"),
        env_file: None,
        remove_networks: Some(vec!["traefik_network"]),
        bridge_network: None,
        custom_network: Some("traefik_network"),
        static_ip: Some(traefik_ip),
        compose_modifier: None,
    };

    deploy_stack(config, server_name, options).await?;

    // Wait for Traefik to start
    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

    // Deploy dynamic route configurations
    let ctx = crate::utils::prepare_server_deployment(config, server_name).await?;
    crate::services::traefik::dynamic::deploy_dynamic_configs(&ctx.ssh, "traefik").await?;

    Ok(())
}

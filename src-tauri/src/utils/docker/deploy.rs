// Generic Docker deployment utilities
use crate::config::Config;
use crate::services::portainer::api::PortainerApiClient;
use crate::utils::prepare_server_deployment;
use anyhow::{Context, Result};
use colored::*;
use serde_yaml::Value;
use std::path::PathBuf;

// Import compose preparation functions
use super::compose_prepare::{prepare_non_unraid_compose_yaml, prepare_unraid_compose_yaml};

/// Deployment options for Docker stacks
pub struct DeployOptions {
    /// Stack name (for Portainer) or project name
    pub stack_name: String,
    /// Compose file path (relative to project root)
    pub compose_file: PathBuf,
    /// Optional environment file path
    pub env_file: Option<PathBuf>,
    /// Networks to remove when preparing for Unraid
    pub remove_networks: Option<Vec<&'static str>>,
    /// Bridge network name (for Unraid deployments)
    pub bridge_network: Option<&'static str>,
    /// Custom network name (for non-Unraid deployments)
    pub custom_network: Option<&'static str>,
    /// Optional static IP for Unraid deployments
    pub static_ip: Option<String>,
    /// Optional callback to modify compose before deployment
    pub compose_modifier: Option<Box<dyn Fn(&mut Value, &Config, &str) -> Result<()>>>,
}

/// Deploy a Docker stack to a server via Portainer API or SSH fallback
///
/// This function automatically determines the best deployment method:
/// 1. Try Portainer API if available (server has Portainer and endpoint exists)
/// 2. Fall back to SSH deployment if Portainer is unavailable
pub async fn deploy_stack(
    config: &Config,
    server_name: &str,
    options: DeployOptions,
) -> Result<()> {
    // Ensure environment variables are loaded
    crate::config::load_env_vars()
        .context("Failed to load environment variables from 1Password")?;

    if !config.server_exists(server_name) {
        anyhow::bail!(
            "Target server ({}) is not in DOCKER_HOSTS list. Available: {:?}",
            server_name,
            config.servers
        );
    }

    // Try Portainer deployment first
    let server_ip = std::env::var(&format!("{}_LOCAL_IP", server_name.to_uppercase()))
        .ok()
        .or_else(|| config.get_local_ip(server_name));

    let portainer_available = match (server_ip, std::env::var("PORTAINER_API_KEY").ok()) {
        (Some(ip), Some(api_key)) if !api_key.trim().is_empty() => {
            let portainer_url = format!("http://{}:9000", ip);
            match PortainerApiClient::new(&portainer_url, &api_key).await {
                Ok(client) => match client.find_endpoint(server_name).await {
                    Ok(Some(_)) => {
                        println!(
                            "{}",
                            format!("  Using Portainer on {} (IP: {})", server_name, ip).cyan()
                        );
                        Some((portainer_url, client, ip))
                    }
                    Ok(None) | Err(_) => {
                        println!(
                                "{}",
                                format!(
                                    "  ⚠ Portainer not available on {} (or endpoint not found). Using SSH instead.",
                                    server_name
                                )
                                .yellow()
                            );
                        None
                    }
                },
                Err(_) => {
                    println!(
                        "{}",
                        format!(
                            "  ⚠ Could not connect to Portainer on {}. Using SSH instead.",
                            server_name
                        )
                        .yellow()
                    );
                    None
                }
            }
        }
        _ => {
            println!(
                "{}",
                format!(
                    "  ⚠ Portainer not configured for {}. Using SSH deployment.",
                    server_name
                )
                .yellow()
            );
            None
        }
    };

    // Try Portainer deployment
    if let Some((portainer_url, client, ip)) = portainer_available {
        println!(
            "{}",
            format!(
                "Connecting to Portainer at {} (IP: {})...",
                portainer_url, ip
            )
            .cyan()
        );

        if let Ok(Some(endpoint)) = client.find_endpoint(server_name).await {
            println!(
                "{}",
                format!(
                    "Deploying {} to {} via Portainer (endpoint: {})...",
                    options.stack_name, server_name, endpoint.name
                )
                .yellow()
            );

            // Read and prepare compose file
            let compose_file_path = config.project_root.join(&options.compose_file);
            if !compose_file_path.exists() {
                anyhow::bail!("Compose file not found: {:?}", compose_file_path);
            }

            let mut compose_content = std::fs::read_to_string(&compose_file_path)
                .context("Failed to read compose file")?;

            // Prepare compose for deployment
            let mut compose: Value =
                serde_yaml::from_str(&compose_content).context("Failed to parse compose file")?;

            let is_unraid = config.is_unraid(server_name);
            if is_unraid {
                let static_ip = options
                    .static_ip
                    .clone()
                    .or_else(|| config.get_local_ip(server_name))
                    .context("Static IP required for Unraid deployment")?;

                prepare_unraid_compose_yaml(
                    &mut compose,
                    &static_ip,
                    options.remove_networks.as_deref(),
                    options.bridge_network,
                )?;
            } else {
                let custom_network = options.custom_network.unwrap_or("traefik_network");
                prepare_non_unraid_compose_yaml(&mut compose, custom_network)?;
            }

            // Apply custom compose modifications if provided
            if let Some(modifier) = &options.compose_modifier {
                modifier(&mut compose, config, server_name)?;
            }

            compose_content =
                serde_yaml::to_string(&compose).context("Failed to serialize compose file")?;

            // Deploy via Portainer API
            match client
                .deploy_stack(endpoint.id, &options.stack_name, &compose_content)
                .await
            {
                Ok(stack_id) => {
                    println!(
                        "{}",
                        format!(
                            "  ✓ {} deployed to {} via Portainer (Stack ID: {})",
                            options.stack_name, server_name, stack_id
                        )
                        .green()
                    );
                    return Ok(());
                }
                Err(e) => {
                    println!(
                        "{}",
                        format!("  ⚠ Portainer API deployment failed: {}", e).yellow()
                    );
                    println!("{}", "  Falling back to SSH deployment...".yellow());
                }
            }
        }
    }

    // Fallback to SSH deployment
    println!(
        "{}",
        format!(
            "Deploying {} to {} via SSH...",
            options.stack_name, server_name
        )
        .yellow()
    );

    let ctx = prepare_server_deployment(config, server_name).await?;

    // Read and prepare compose file
    let compose_file_path = config.project_root.join(&options.compose_file);
    if !compose_file_path.exists() {
        anyhow::bail!("Compose file not found: {:?}", compose_file_path);
    }

    let compose_content =
        std::fs::read_to_string(&compose_file_path).context("Failed to read compose file")?;

    // Prepare compose for deployment
    let mut compose: Value =
        serde_yaml::from_str(&compose_content).context("Failed to parse compose file")?;

    let is_unraid = config.is_unraid(server_name)
        || crate::services::traefik::network::check_is_unraid(&ctx.ssh)
            .await
            .unwrap_or(false);

    if is_unraid {
        let static_ip = options
            .static_ip
            .clone()
            .or_else(|| config.get_local_ip(server_name))
            .unwrap_or_else(|| "10.10.10.10".to_string());

        prepare_unraid_compose_yaml(
            &mut compose,
            &static_ip,
            options.remove_networks.as_deref(),
            options.bridge_network,
        )?;
    } else {
        let custom_network = options.custom_network.unwrap_or("traefik_network");
        prepare_non_unraid_compose_yaml(&mut compose, custom_network)?;
    }

    // Apply custom compose modifications if provided
    if let Some(modifier) = &options.compose_modifier {
        modifier(&mut compose, config, server_name)?;
    }

    let final_compose_content =
        serde_yaml::to_string(&compose).context("Failed to serialize compose file")?;

    // Write compose file to server
    let remote_compose_file = format!("/tmp/{}-{}.yaml", options.stack_name, server_name);
    let write_cmd = format!(
        "cat > {} << 'COMPOSE_EOF'\n{}\nCOMPOSE_EOF",
        remote_compose_file, final_compose_content
    );
    ctx.ssh
        .execute_success(&write_cmd)
        .context("Failed to write compose file to server")?;

    // Deploy via docker compose
    ctx.container_manager
        .compose_up(
            &ctx.compose_cmd,
            &remote_compose_file,
            options.env_file.as_deref().and_then(|p| p.to_str()),
        )
        .await
        .context("Failed to deploy stack via docker compose")?;

    println!(
        "{}",
        format!(
            "  ✓ {} deployed to {} via SSH",
            options.stack_name, server_name
        )
        .green()
    );

    Ok(())
}

// Update command handler - updates existing installations
use crate::config::Config;
use crate::services::{CaddyService, PortainerService};
use crate::utils::build_kepler;
use crate::utils::logger::{info_msg, print_info, print_success};
use anyhow::{Context, Result};
use tracing::info;

pub async fn handle_update(
    target: String,
    server: Option<String>,
    build: bool,
    docker: bool,
) -> Result<()> {
    let config = Config::load()?;

    // Determine if target is a server name or service name
    let is_server = config.server_exists(&target);

    if is_server {
        // Target is a server name - update all services on that server
        handle_update_server(&target, &config).await?;
    } else {
        // Target is a service name - update the service
        let service = &target;
        let server_name = server.as_deref();

        print_info(&format!("Updating service '{}'...", service));

        if build && service == "kepler" {
        info!(target: "kepler", "Building CLI before update");
        build_kepler().await?;
            info!(target: "kepler", "Build complete");
        }

        handle_update_service(service, server_name, &config, docker).await?;
    }

    Ok(())
}

async fn handle_update_server(server_name: &str, config: &Config) -> Result<()> {
    info_msg(&format!("Updating all services on server: {}", server_name));

    // Check if server exists
    if !config.server_exists(server_name) {
        anyhow::bail!("Server '{}' not found in configuration", server_name);
    }

    // Update Portainer if it's on this server
    if let Some(portainer_host) = &config.portainer_host {
        if portainer_host == server_name {
            print_info("Updating Portainer...");
            PortainerService::deploy_portainer(config, Some(server_name)).await?;
        }
    }

    // Update Caddy if it's on this server
    if let Some(caddy_server) = &config.caddy_server {
        if caddy_server == server_name {
            print_info("Updating Caddy...");
            CaddyService::deploy_with_options(config, true).await?;
        }
    }

    print_success(&format!("All services updated on server '{}'", server_name));
    Ok(())
}

async fn handle_update_service(
    service: &str,
    server: Option<&str>,
    config: &Config,
    docker: bool,
) -> Result<()> {
    // Ensure environment variables are loaded
    crate::config::load_env_vars()
        .context("Failed to load environment variables from 1Password")?;

    match service.to_lowercase().as_str() {
        "kepler" => {
            let target = server.unwrap_or("all");
            if docker {
                info!(target: "kepler", "Building and pushing Docker image");
                PortainerService::build_and_push_docker_image(config).await?;
                info!(target: "kepler", "Docker image built and pushed");
            }

            info!(target: "kepler", service = "kepler", target = %target, "Updating Kepler");
            PortainerService::deploy_kepler_via_portainer(config, target, true).await?;
            print_success("Kepler updated successfully");
        }
        "portainer" => {
            let server_opt = server.map(|s| s.to_string());
            info!(target: "kepler", service = "portainer", server = ?server_opt, "Updating Portainer");
            PortainerService::deploy_portainer(config, server_opt.as_deref()).await?;
            print_success("Portainer updated successfully");
        }
        "caddy" | "traefik" => {
            // Determine target server
            let caddy_server = server
                .map(|s| s.to_string())
                .or_else(|| config.caddy_server.clone())
                .context(
                    "Cannot determine Caddy server. Set CADDY_SERVER or provide server argument.",
                )?;

            info!(target: "kepler", service = "caddy", server = %caddy_server, "Updating Caddy");
            info!(target: "kepler", server = %caddy_server, "Updating on server");

            // Use deploy_with_options with skip_provision=true
            CaddyService::deploy_with_options(config, true).await?;
            print_success("Caddy updated successfully");
        }
        _ => {
            anyhow::bail!(
                "Unknown service: {}. Supported services: kepler, portainer, caddy",
                service
            );
        }
    }

    Ok(())
}

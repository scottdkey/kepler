// Remove command handler - removes services or cleans up servers
use super::service_actions::handle_service_action;
use crate::config::Config;
use crate::utils::docker::ContainerManager;
use crate::utils::logger::{info_msg, print_info, print_success, print_warning};
use crate::utils::prepare_server_deployment;
use anyhow::{Context, Result};
use tracing::info;

pub async fn handle_remove(target: String, server: Option<String>) -> Result<()> {
    let config = Config::load()?;

    // Determine if target is a server name or service name
    let is_server = config.server_exists(&target);

    if is_server {
        // Target is a server name - remove all services from that server
        handle_remove_server(&target, &config).await?;
    } else {
        // Target is a service name - remove the service
        let service = &target;
        let server_name = server
            .as_deref()
            .context("Server name is required when removing a service")?;

        print_info(&format!(
            "Removing service '{}' from server '{}'...",
            service, server_name
        ));
        handle_remove_service(service, server_name, &config).await?;
    }

    Ok(())
}

async fn handle_remove_server(server_name: &str, config: &Config) -> Result<()> {
    info_msg(&format!(
        "Removing all services from server: {}",
        server_name
    ));

    // Verify server exists
    if !config.server_exists(server_name) {
        anyhow::bail!(
            "Server '{}' not found in configuration. Available servers: {:?}",
            server_name,
            config.servers
        );
    }

    info!(
        target: "kepler",
        command = "remove",
        server = %server_name,
        "Removing all services from server"
    );

    // Prepare deployment context
    let ctx = prepare_server_deployment(config, server_name).await?;
    let container_manager = &ctx.container_manager;

    // Remove services in reverse order of dependency
    // 1. Remove Caddy (if on this server)
    if let Some(caddy_server) = &config.caddy_server {
        if caddy_server == server_name {
            info!(target: "kepler", service = "caddy", "Removing Caddy");
            if let Err(e) = remove_caddy(container_manager).await {
                print_warning(&format!("Failed to remove Caddy: {}", e));
            }
        }
    }

    // 2. Remove Portainer (if on this server)
    if let Some(portainer_host) = &config.portainer_host {
        if portainer_host == server_name {
            info!(target: "kepler", service = "portainer", "Removing Portainer");
            if let Err(e) = remove_portainer(container_manager).await {
                print_warning(&format!("Failed to remove Portainer: {}", e));
            }
        }
    }

    // 3. Remove Kepler (if on this server)
    info!(target: "kepler", service = "kepler", "Removing Kepler");
    if let Err(e) = remove_kepler(config, server_name).await {
        print_warning(&format!("Failed to remove Kepler: {}", e));
    }

    // Clean up networks
    info!(target: "kepler", "Cleaning up networks");
    let networks_to_remove = vec!["traefik_network", "caddy_network", "portainer_network"];
    for network in networks_to_remove {
        if let Err(e) = container_manager.remove_network(network).await {
            // Ignore errors for networks that don't exist
            if !e.to_string().contains("not found") {
                print_warning(&format!("Failed to remove network {}: {}", network, e));
            }
        }
    }

    print_success(&format!(
        "All services removed from server '{}'",
        server_name
    ));
    Ok(())
}

async fn handle_remove_service(service: &str, server_name: &str, config: &Config) -> Result<()> {
    // Handle special services that use service_actions
    match service.to_lowercase().as_str() {
        "envs" => {
            // Use service_actions for envs
        handle_service_action(
            "uninstall",
                service,
                Some(server_name),
                config,
            false,
            false,
            false,
        )
        .await?;
            print_success(&format!("Service '{}' removed", service));
            return Ok(());
        }
        _ => {}
    }

    // Verify server exists for other services
    if !config.server_exists(server_name) {
        anyhow::bail!(
            "Server '{}' not found in configuration. Available servers: {:?}",
            server_name,
            config.servers
        );
    }

    let ctx = prepare_server_deployment(config, server_name).await?;
    let container_manager = &ctx.container_manager;

    match service.to_lowercase().as_str() {
        "kepler" => {
            remove_kepler(config, server_name).await?;
        }
        "portainer" => {
            remove_portainer(container_manager).await?;
        }
        "caddy" | "traefik" => {
            remove_caddy(container_manager).await?;
        }
        _ => {
            // Try service_actions as fallback
            if let Err(e) = handle_service_action(
                "uninstall",
                service,
                Some(server_name),
                config,
                false,
                false,
                false,
            )
            .await
            {
                anyhow::bail!(
                    "Unknown service: {}. Supported services: kepler, portainer, caddy, envs. Error: {}",
                    service,
                    e
                );
            }
        }
    }

    print_success(&format!(
        "Service '{}' removed from server '{}'",
        service, server_name
    ));
    Ok(())
}

async fn remove_kepler(_config: &Config, _server_name: &str) -> Result<()> {
    // Remove Kepler stack from Portainer
    // This would need to be implemented in PortainerService
    print_warning(&"Kepler removal not yet fully implemented".to_string());
    Ok(())
}

async fn remove_portainer(container_manager: &ContainerManager) -> Result<()> {
    // Stop and remove Portainer container
    container_manager.stop_container("portainer").await?;
    container_manager.remove_container("portainer").await?;
    print_success("Portainer removed");
    Ok(())
}

async fn remove_caddy(container_manager: &ContainerManager) -> Result<()> {
    // Stop and remove Caddy container
    container_manager.stop_container("caddy").await?;
    container_manager.remove_container("caddy").await?;
    print_success("Caddy removed");
    Ok(())
}

// Service action handler (install, update, remove/uninstall)
use crate::config::Config;
use crate::services::{CaddyService, PortainerService};
use crate::utils::onepassword;
use anyhow::{Context, Result};
use colored::*;
use tracing::info;

/// Handle service actions (install, update, remove/uninstall)
/// Note: "remove" and "uninstall" are treated as the same action
pub async fn handle_service_action(
    action: &str,
    service: &str,
    server: Option<&str>,
    config: &Config,
    no_ui: bool,
    reset: bool,
    docker: bool,
) -> Result<()> {
    // Normalize action: treat "remove" and "uninstall" as the same
    let normalized_action = match action {
        "remove" => "uninstall",
        a => a,
    };

    // Ensure environment variables are loaded
    crate::config::load_env_vars()
        .context("Failed to load environment variables from 1Password")?;

    match service.to_lowercase().as_str() {
        "envs" => match normalized_action {
            "install" | "update" => {
                if reset {
                    // Reset: Pull from 1Password and regenerate env.example
                    info!(target: "kepler", action = %action, service = "envs", reset = true, "Generating env.example from 1Password");
                    onepassword::generate_env_example_from_1password()?;
                    info!(target: "kepler", action = %action, service = "envs", reset = true, "env.example regenerated from 1Password");
                } else {
                    // Update: Sync from env.example to 1Password
                    info!(target: "kepler", action = %action, service = "envs", "Syncing env.example to 1Password");
                    onepassword::update_from_env_example()?;
                    info!(target: "kepler", action = %action, service = "envs", "1Password updated from env.example");
                }
            }
            "uninstall" => {
                info!(target: "kepler", action = "uninstall", service = "envs", "Removing unused envs from 1Password");
                onepassword::cleanup_unused_vars()?;
                info!(target: "kepler", action = "uninstall", service = "envs", "Envs cleanup completed");
            }
            _ => {
                anyhow::bail!("Action '{}' not supported for envs service", action);
            }
        },
        "kepler" => {
            let target = server.unwrap_or("all");
            match normalized_action {
                "install" | "update" => {
                    // Build and push Docker image if requested
                    if docker {
                        info!(target: "kepler", "Building and pushing Docker image");
                        println!(
                            "{}",
                            format!("Building and pushing Docker image...").yellow()
                        );
                        PortainerService::build_and_push_docker_image(config).await?;
                        println!("{}", format!("✓ Docker image built and pushed").green());
                        println!();
                    }

                    info!(target: "kepler", action = %action, service = "kepler", target = %target, "Starting Kepler deployment");
                    println!(
                        "{}",
                        format!("{}ing Kepler to {}...", action, target).green()
                    );
                    PortainerService::deploy_kepler_via_portainer(config, target, !no_ui).await?;
                    info!(target: "kepler", action = %normalized_action, service = "kepler", target = %target, "Kepler {} completed", normalized_action);
                }
                "uninstall" => {
                    anyhow::bail!("Uninstall not yet implemented for kepler service");
                }
                _ => {
                    anyhow::bail!("Action '{}' not supported for kepler service", action);
                }
            }
        }
        "portainer" => match normalized_action {
            "install" | "update" => {
                let server_opt = server.map(|s| s.to_string());
                info!(target: "kepler", action = %normalized_action, service = "portainer", server = ?server_opt, "Starting Portainer deployment");
                println!(
                    "{}",
                    format!("{}ing Portainer...", normalized_action).green()
                );
                PortainerService::deploy_portainer(config, server_opt.as_deref()).await?;
                info!(target: "kepler", action = %normalized_action, service = "portainer", "Portainer {} completed", normalized_action);
            }
            "uninstall" => {
                anyhow::bail!("Uninstall not yet implemented for portainer service");
            }
            _ => {
                anyhow::bail!("Action '{}' not supported for portainer service", action);
            }
        },
        "caddy" | "traefik" => {
            // Support both "caddy" and "traefik" for backward compatibility
            let service_name = if service.to_lowercase() == "traefik" {
                "caddy"
            } else {
                "caddy"
            };

            // Get the server to deploy to (from CADDY_SERVER env var or provided server or default)
            let caddy_server = server
                .map(|s| s.to_string())
                .or_else(|| std::env::var("CADDY_SERVER").ok())
                .or_else(|| std::env::var("TRAEFIK_SERVER").ok()) // Backward compatibility
                .or_else(|| config.caddy_server.clone())
                .or_else(|| config.servers.first().map(|s| s.clone()))
                .context(
                    "Cannot determine Caddy server. Set CADDY_SERVER or provide server argument.",
                )?;

            match normalized_action {
                "install" | "update" => {
                    info!(target: "kepler", action = %normalized_action, service = %service_name, server = %caddy_server, "Starting Caddy deployment");
                    println!(
                        "{}",
                        format!("{}ing Caddy to {}...", normalized_action, caddy_server).green()
                    );
                    println!(
                        "{}",
                        format!("  Deploying to server: {}", caddy_server).cyan()
                    );
                    CaddyService::deploy(config).await?;
                    info!(target: "kepler", action = %normalized_action, service = %service_name, server = %caddy_server, "Caddy {} completed", normalized_action);
                }
                "uninstall" => {
                    anyhow::bail!("Uninstall not yet implemented for caddy service");
                }
                _ => {
                    anyhow::bail!("Action '{}' not supported for caddy service", action);
                }
            }
        }
        _ => {
            anyhow::bail!(
                "Unknown service: {}. Supported services: kepler, portainer, caddy, envs",
                service
            );
        }
    }

    Ok(())
}

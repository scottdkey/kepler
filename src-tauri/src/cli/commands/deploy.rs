// Deploy command handler - deploys everything to all configured servers (provisions if needed)
use crate::config::Config;
use crate::services::{CaddyService, PortainerService};
use anyhow::Result;
use colored::*;
use tracing::info;

pub async fn handle_deploy() -> Result<()> {
    let config = Config::load()?;

    info!(target: "kepler", command = "deploy", "Deploying all services to all configured servers");
    println!(
        "{}",
        "Deploying all services to all configured servers...".green()
    );
    println!();

    // Deploy Portainer to all servers (this will provision if needed)
    println!("{}", "Deploying Portainer...".yellow());
    PortainerService::deploy_portainer(&config, None).await?;
    println!();

    // Deploy Caddy to the configured Caddy server (this will provision if needed)
    if let Some(caddy_server) = &config.caddy_server {
        println!(
            "{}",
            format!("Deploying Caddy to {}...", caddy_server).yellow()
        );
        // Use deploy_with_options which handles provisioning automatically
        CaddyService::deploy_with_options(&config, false).await?;
        println!();
    } else {
        println!(
            "{}",
            "⚠ No Caddy server configured, skipping Caddy deployment".yellow()
        );
    }

    println!("{}", "✓ Deployment complete".green());
    Ok(())
}

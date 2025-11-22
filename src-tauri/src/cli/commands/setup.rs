// Setup command handler
use super::super::args::SetupCommands;
use crate::services::{CloudflareService, PortainerService, TailscaleService};
use anyhow::Result;
use tracing::info;

pub async fn handle_setup(service: SetupCommands) -> Result<()> {
    match service {
        SetupCommands::Cloudflare => {
            info!(target: "kepler", command = "setup", service = "cloudflare", "Setting up Cloudflare");
            CloudflareService::setup_token().await?;
            info!(target: "kepler", command = "setup", service = "cloudflare", "Cloudflare setup completed");
        }
        SetupCommands::Tailscale => {
            info!(target: "kepler", command = "setup", service = "tailscale", "Setting up Tailscale");
            TailscaleService::setup_token().await?;
            info!(target: "kepler", command = "setup", service = "tailscale", "Tailscale setup completed");
        }
        SetupCommands::Portainer => {
            info!(target: "kepler", command = "setup", service = "portainer", "Setting up Portainer");
            PortainerService::setup_api_key().await?;
            info!(target: "kepler", command = "setup", service = "portainer", "Portainer setup completed");
        }
        SetupCommands::GitHub => {
            info!(target: "kepler", command = "setup", service = "github", "Setting up GitHub token");
            PortainerService::setup_github_token().await?;
            info!(target: "kepler", command = "setup", service = "github", "GitHub token setup completed");
        }
    }
    Ok(())
}

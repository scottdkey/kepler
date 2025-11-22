// Cleanup command handler
use crate::config::Config;
use crate::utils::cleanup_services;
use anyhow::Result;
use tracing::info;

pub async fn handle_cleanup(server: Option<String>) -> Result<()> {
    let config = Config::load()?;
    let target = server.as_deref().unwrap_or("all");
    info!(target: "kepler", command = "cleanup", target = %target, "Starting service cleanup");
    cleanup_services(&config, target).await?;
    info!(target: "kepler", command = "cleanup", target = %target, "Service cleanup completed");
    Ok(())
}

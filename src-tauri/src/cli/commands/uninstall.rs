// Uninstall command handler
use super::service_actions::handle_service_action;
use crate::config::Config;
use anyhow::Result;

pub async fn handle_uninstall(service: String, server: Option<String>) -> Result<()> {
    let config = Config::load()?;
    handle_service_action(
        "uninstall",
        &service,
        server.as_deref(),
        &config,
        false,
        false,
        false,
    )
    .await?;
    Ok(())
}

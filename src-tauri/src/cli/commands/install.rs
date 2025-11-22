// Install command handler
use super::service_actions::handle_service_action;
use crate::config::Config;
use crate::utils::build_kepler;
use anyhow::Result;
use colored::*;
use tracing::info;

pub async fn handle_install(
    service: String,
    server: Option<String>,
    build: bool,
    docker: bool,
    no_ui: bool,
) -> Result<()> {
    if build {
        info!(target: "kepler", "Building CLI before installation");
        println!("{}", "Building kepler CLI...".yellow());
        build_kepler().await?;
        println!("{}", "✓ Build complete".green());
        println!();
    }

    let config = Config::load()?;
    handle_service_action(
        "install",
        &service,
        server.as_deref(),
        &config,
        no_ui,
        false,
        docker,
    )
    .await?;
    Ok(())
}

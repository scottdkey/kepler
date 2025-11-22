// Build command handler
use crate::utils::build_kepler;
use anyhow::Result;
use colored::*;
use tracing::info;

pub async fn handle_build(cli_only: bool) -> Result<()> {
    if cli_only {
        info!(target: "kepler", command = "build", cli_only = true, "Building kepler CLI");
        println!("{}", "Building kepler CLI...".green());
        build_kepler().await?;
        println!("{}", "✓ CLI build complete".green());
    } else {
        info!(target: "kepler", command = "build", "Building everything");
        println!("{}", "Building everything...".green());
        // For now, building everything means building the CLI
        // In the future, this could build other components
        build_kepler().await?;
        println!("{}", "✓ Build complete".green());
    }
    Ok(())
}

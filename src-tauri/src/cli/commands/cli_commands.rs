// CLI install/uninstall command handler
use super::super::args::CliCommands;
use crate::utils::{build_and_install, install, uninstall};
use anyhow::Result;
use tracing::info;

pub async fn handle_cli_commands(action: CliCommands) -> Result<()> {
    match action {
        CliCommands::Install { build } => {
            info!(target: "kepler", command = "cli install", build, "Installing kepler CLI");
            if build {
                build_and_install().await?;
            } else {
                install().await?;
            }
            info!(target: "kepler", command = "cli install", "kepler CLI installation completed");
        }
        CliCommands::Uninstall => {
            info!(target: "kepler", command = "cli uninstall", "Uninstalling kepler CLI");
            uninstall().await?;
            info!(target: "kepler", command = "cli uninstall", "kepler CLI uninstallation completed");
        }
    }
    Ok(())
}

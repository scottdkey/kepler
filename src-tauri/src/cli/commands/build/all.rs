// Build all platforms
use crate::commands::build::tauri::{build_tauri_app, TauriBuildConfig};
use anyhow::Result;
use colored::*;

/// Build all application binaries (all platforms)
pub async fn build_all_apps() -> Result<()> {
    println!(
        "{}",
        "Building all application binaries (release)...".green()
    );

    let config = TauriBuildConfig::all(true);
    build_tauri_app(config).await?;

    println!(
        "{}",
        "✓ All application binaries built successfully".green()
    );
    Ok(())
}

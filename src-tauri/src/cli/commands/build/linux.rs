// Linux build functions
use crate::commands::build::tauri::{build_tauri_app, TauriBuildConfig};
use anyhow::Result;
use colored::*;

/// Build Linux binaries
pub async fn build_linux(release: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building Linux binaries ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let config = TauriBuildConfig::linux(release);
    build_tauri_app(config).await?;

    println!("{}", "✓ Linux binaries built successfully".green());
    Ok(())
}

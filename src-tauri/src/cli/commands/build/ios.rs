// iOS build functions
use crate::commands::build::utils::find_project_root;
use crate::utils::{get_default_timeout, spawn_and_wait_with_timeout};
use anyhow::Result;
use colored::*;
use tokio::process::Command;

/// Build iOS app using npm scripts
/// This uses Tauri's npm scripts which handle the build correctly
/// If push is true, uploads to TestFlight
pub async fn build_ios(release: bool, push: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building iOS app ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;

    // Use npx to run tauri build directly - this avoids npm script argument parsing issues
    // tauri build builds in release mode by default, use --debug for debug builds
    // npx tauri build --target aarch64-apple-ios (release) or --debug (debug)
    let npm_cmd = if cfg!(windows) { "npx.cmd" } else { "npx" };
    let mut tauri_build = Command::new(npm_cmd);
    tauri_build.arg("tauri").arg("build");
    tauri_build.arg("--target").arg("aarch64-apple-ios");

    if !release {
        tauri_build.arg("--debug");
    }

    tauri_build.current_dir(&project_root);
    tauri_build.stdout(std::process::Stdio::inherit());
    tauri_build.stderr(std::process::Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            tauri_build.pre_exec(|| Ok(()));
        }
    }

    let status = spawn_and_wait_with_timeout(
        tauri_build,
        "npx tauri build ios",
        get_default_timeout("build"),
    )
    .await?;

    if !status.success() {
        anyhow::bail!("iOS build failed");
    }

    // Find the built .app bundle - Tauri builds to gen/apple/build/
    let configuration = if release { "Release" } else { "Debug" };
    let platform_type = "iphoneos";

    let app_locations = vec![
        // Primary location: gen/apple/build/Release-iphoneos/Kepler.app
        project_root
            .join("src-tauri")
            .join("gen")
            .join("apple")
            .join("build")
            .join(format!("{}-{}", configuration, platform_type))
            .join("Kepler.app"),
        // Alternative: xcarchive location
        project_root
            .join("src-tauri")
            .join("gen")
            .join("apple")
            .join("build")
            .join("kepler_iOS.xcarchive")
            .join("Products")
            .join("Applications")
            .join("Kepler.app"),
        // Debug builds might be in target directory
        project_root
            .join("src-tauri")
            .join("target")
            .join("aarch64-apple-ios")
            .join(if release { "release" } else { "debug" })
            .join("Kepler.app"),
    ];

    let mut found = false;
    for app_bundle in &app_locations {
        if app_bundle.exists() {
            println!(
                "{}",
                format!("✓ iOS app bundle created at: {:?}", app_bundle).green()
            );
            found = true;
            break;
        }
    }

    if !found {
        eprintln!(
            "{}",
            "⚠ App bundle location not found, but build may have succeeded".yellow()
        );
    }

    // Push to TestFlight if requested
    if push {
        push_to_testflight(&project_root, release).await?;
    }

    Ok(())
}

/// Push iOS app to TestFlight
async fn push_to_testflight(project_root: &std::path::Path, release: bool) -> Result<()> {
    use anyhow::Context;
    use tokio::process::Command;

    if !release {
        anyhow::bail!("TestFlight upload requires a release build. Use --release flag.");
    }

    println!("{}", "Uploading to TestFlight...".yellow());

    // Find the .ipa file (Tauri creates this during build)
    let ipa_locations = vec![
        project_root
            .join("src-tauri")
            .join("gen")
            .join("apple")
            .join("build")
            .join("Release-iphoneos")
            .join("Kepler.ipa"),
        project_root
            .join("src-tauri")
            .join("gen")
            .join("apple")
            .join("build")
            .join("kepler_iOS.ipa"),
    ];

    let ipa_path = ipa_locations
        .iter()
        .find(|p| p.exists())
        .ok_or_else(|| anyhow::anyhow!("IPA file not found. Build may have failed."))?;

    println!("{}", format!("  Found IPA: {}", ipa_path.display()).cyan());

    // Get App Store Connect API key from environment
    // Required: APP_STORE_CONNECT_API_KEY_ID, APP_STORE_CONNECT_ISSUER_ID, APP_STORE_CONNECT_API_KEY_PATH
    let api_key_id = std::env::var("APP_STORE_CONNECT_API_KEY_ID")
        .context("APP_STORE_CONNECT_API_KEY_ID environment variable not set")?;
    let issuer_id = std::env::var("APP_STORE_CONNECT_ISSUER_ID")
        .context("APP_STORE_CONNECT_ISSUER_ID environment variable not set")?;
    let _api_key_path = std::env::var("APP_STORE_CONNECT_API_KEY_PATH")
        .context("APP_STORE_CONNECT_API_KEY_PATH environment variable not set")?;

    // Use xcrun altool to upload to TestFlight
    // Note: altool is deprecated but still works. For newer systems, use notarytool + App Store Connect API
    let mut upload_cmd = Command::new("xcrun");
    upload_cmd
        .arg("altool")
        .arg("--upload-app")
        .arg("--type")
        .arg("ios")
        .arg("--file")
        .arg(ipa_path)
        .arg("--apiKey")
        .arg(&api_key_id)
        .arg("--apiIssuer")
        .arg(&issuer_id);

    upload_cmd.stdout(std::process::Stdio::inherit());
    upload_cmd.stderr(std::process::Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            upload_cmd.pre_exec(|| Ok(()));
        }
    }

    let status = spawn_and_wait_with_timeout(
        upload_cmd,
        "xcrun altool upload-app",
        get_default_timeout("upload"),
    )
    .await?;

    if !status.success() {
        anyhow::bail!("TestFlight upload failed");
    }

    println!("{}", "✓ App uploaded to TestFlight successfully".green());
    Ok(())
}

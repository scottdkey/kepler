// macOS build functions
use crate::commands::build::tauri::{build_tauri_app, TauriBuildConfig};
use crate::commands::build::utils::find_project_root;
use anyhow::Result;
use colored::*;

/// Build macOS binaries
/// If push is true, uploads to GitHub artifacts/releases
pub async fn build_mac(release: bool, push: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building macOS binaries ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;
    let config = TauriBuildConfig::macos(release);

    // Build the app - this may fail on bundling but still produce a binary
    let build_result = build_tauri_app(config).await;

    // Check if binary was actually built (even if bundling failed)
    let build_dir = if release {
        project_root
            .join("src-tauri")
            .join("target")
            .join("release")
    } else {
        project_root.join("src-tauri").join("target").join("debug")
    };
    let binary_exists = build_dir.join("kepler-app").exists();

    // Check for bundling failures
    let bundling_failed = if let Err(ref e) = build_result {
        let error_msg = e.to_string();
        error_msg.contains("failed to bundle") || error_msg.contains("bundle_dmg.sh")
    } else {
        false
    };

    // Determine success/failure
    // Priority: Check if binary exists FIRST (this is the real indicator of success)
    // Bundling can fail with non-zero exit code even when binary is built successfully
    if binary_exists {
        // Binary was built successfully - this is what matters
        if bundling_failed {
            // Bundling failed but binary exists
            println!("{}", "".yellow());
            println!(
                "{}",
                "⚠ DMG bundling failed, but binary was built successfully".yellow()
            );
            println!(
                "{}",
                format!(
                    "✓ macOS binary built successfully: {}",
                    build_dir.join("kepler-app").display()
                )
                .green()
            );
            println!(
                "{}",
                "  Note: DMG creation may require additional setup or permissions.".cyan()
            );
        } else {
            // Everything succeeded
            println!("{}", "✓ macOS binaries built successfully".green());
        }

        // Push to GitHub artifacts if requested
        if push {
            push_to_github_artifacts(&project_root, release, &build_dir).await?;
        }

        Ok(())
    } else if let Err(e) = build_result {
        // Build failed - no binary and error occurred
        eprintln!("{}", "❌ macOS build failed.".red());
        Err(e)
    } else {
        // Status says success but binary doesn't exist - this shouldn't happen
        eprintln!(
            "{}",
            "❌ macOS build failed - binary not found despite successful exit code.".red()
        );
        anyhow::bail!(
            "macOS build failed: binary not found at {}",
            build_dir.join("kepler-app").display()
        )
    }
}

/// Push macOS build artifacts to GitHub artifacts/releases
async fn push_to_github_artifacts(
    project_root: &std::path::Path,
    release: bool,
    build_dir: &std::path::Path,
) -> Result<()> {
    use crate::commands::build::utils::{get_git_commit_hash, get_github_repo_info};
    use anyhow::Context;

    if !release {
        anyhow::bail!("GitHub artifacts upload requires a release build. Use --release flag.");
    }

    println!("{}", "Uploading to GitHub artifacts...".yellow());

    // Get GitHub token
    let github_token =
        std::env::var("GITHUB_TOKEN").context("GITHUB_TOKEN environment variable not set")?;

    // Get repository info
    let project_root_buf = project_root.to_path_buf();
    let (repo_owner, repo_name) = get_github_repo_info(&project_root_buf)?;
    let commit_hash = get_git_commit_hash(&project_root_buf)?;

    // Find the .app bundle
    let app_bundle = project_root
        .join("src-tauri")
        .join("target")
        .join("release")
        .join("bundle")
        .join("macos")
        .join("Kepler.app");

    if !app_bundle.exists() {
        anyhow::bail!("App bundle not found at: {}", app_bundle.display());
    }

    println!(
        "{}",
        format!("  Found app bundle: {}", app_bundle.display()).cyan()
    );

    // Create a zip of the app bundle
    let zip_path = build_dir.join("Kepler-macOS.zip");
    println!("{}", "Creating zip archive...".yellow());

    let mut zip_cmd = std::process::Command::new("zip");
    zip_cmd
        .arg("-r")
        .arg(&zip_path)
        .arg(&app_bundle)
        .current_dir(&build_dir);

    let zip_status = zip_cmd.status().context("Failed to create zip archive")?;
    if !zip_status.success() {
        anyhow::bail!("Failed to create zip archive");
    }

    println!("{}", format!("  Created: {}", zip_path.display()).cyan());

    // Upload to GitHub Release or Artifacts
    // Check if we're in a GitHub Actions environment
    if std::env::var("GITHUB_ACTIONS").is_ok() {
        // In GitHub Actions, use the upload-artifact action (via environment)
        println!(
            "{}",
            "GitHub Actions detected - artifacts will be uploaded automatically".cyan()
        );
        println!("{}", format!("  Artifact: {}", zip_path.display()).cyan());
    } else {
        // Upload to GitHub Release using the API
        println!("{}", "Uploading to GitHub Release...".yellow());

        // Get or create a release for this commit
        let release_tag = format!("v{}", env!("CARGO_PKG_VERSION"));

        use reqwest::Client;
        let client = Client::new();
        let api_url = format!(
            "https://api.github.com/repos/{}/{}/releases/tags/{}",
            repo_owner, repo_name, release_tag
        );

        // Check if release exists
        let response = client
            .get(&api_url)
            .header("Authorization", format!("Bearer {}", github_token))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()
            .await
            .context("Failed to check for existing release")?;

        let release_id = if response.status() == 200 {
            let release: serde_json::Value = response.json().await?;
            release["id"].as_u64().unwrap()
        } else {
            // Create new release
            let create_url = format!(
                "https://api.github.com/repos/{}/{}/releases",
                repo_owner, repo_name
            );
            let create_response = client
                .post(&create_url)
                .header("Authorization", format!("Bearer {}", github_token))
                .header("Accept", "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
                .json(&serde_json::json!({
                    "tag_name": release_tag,
                    "name": format!("Release {}", release_tag),
                    "body": format!("Release for commit {}", commit_hash),
                    "draft": false,
                    "prerelease": false
                }))
                .send()
                .await
                .context("Failed to create release")?;

            if !create_response.status().is_success() {
                anyhow::bail!("Failed to create GitHub release");
            }

            let release: serde_json::Value = create_response.json().await?;
            release["id"].as_u64().unwrap()
        };

        // Upload the asset
        let upload_url = format!(
            "https://uploads.github.com/repos/{}/{}/releases/{}/assets?name=Kepler-macOS.zip",
            repo_owner, repo_name, release_id
        );

        let file_data = std::fs::read(&zip_path).context("Failed to read zip file")?;
        let upload_response = client
            .post(&upload_url)
            .header("Authorization", format!("Bearer {}", github_token))
            .header("Content-Type", "application/zip")
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .body(file_data)
            .send()
            .await
            .context("Failed to upload asset")?;

        if !upload_response.status().is_success() {
            anyhow::bail!("Failed to upload asset to GitHub release");
        }

        println!(
            "{}",
            "✓ App uploaded to GitHub release successfully".green()
        );
        println!(
            "{}",
            format!(
                "  Release: https://github.com/{}/{}/releases/tag/{}",
                repo_owner, repo_name, release_tag
            )
            .cyan()
        );
    }

    Ok(())
}

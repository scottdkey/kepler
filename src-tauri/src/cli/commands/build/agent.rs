// Agent build functions (Docker container)
use crate::commands::build::utils::{find_project_root, get_git_commit_hash, get_github_repo_info};
use crate::utils::{get_default_timeout, spawn_and_wait_with_timeout};
use anyhow::{Context, Result};
use colored::*;
use tokio::process::Command;
use tracing::warn;

/// Build Docker container for kepler agent
/// If push is true, also pushes to GitHub Container Registry
pub async fn build_agent(push: bool) -> Result<()> {
    println!("{}", "Building agent Docker container...".green());

    let project_root = find_project_root()?;

    // First build the web app
    println!("{}", "Building web app...".yellow());
    let mut npm_cmd = Command::new("npm");
    npm_cmd.arg("run").arg("build");
    npm_cmd.current_dir(&project_root);
    npm_cmd.stdout(std::process::Stdio::inherit());
    npm_cmd.stderr(std::process::Stdio::inherit());
    // CRITICAL: Stay in same process group - no exceptions
    #[cfg(unix)]
    {
        unsafe {
            npm_cmd.pre_exec(|| Ok(())); // Explicitly stay in same process group
        }
    }

    let status =
        spawn_and_wait_with_timeout(npm_cmd, "npm build", get_default_timeout("build")).await?;
    if !status.success() {
        anyhow::bail!("Web app build failed");
    }

    // Get git commit hash
    let commit_hash = get_git_commit_hash(&project_root)?;
    println!("{}", format!("  Git commit: {}", commit_hash).cyan());

    // Get GitHub repository info
    let (repo_owner, _repo_name) = get_github_repo_info(&project_root)?;
    let image_name = format!("ghcr.io/{}/kepler", repo_owner);
    let image_tag = format!("{}:{}", image_name, commit_hash);
    let image_latest = format!("{}:latest", image_name);

    println!("{}", format!("  Image: {}", image_tag).cyan());
    println!("{}", format!("  Latest: {}", image_latest).cyan());

    // Build Docker image with both tags
    println!("{}", "Building Docker image...".yellow());
    let mut docker_cmd = Command::new("docker");
    docker_cmd
        .arg("build")
        .arg("-t")
        .arg(&image_tag)
        .arg("-t")
        .arg(&image_latest)
        .arg(".");
    docker_cmd.current_dir(&project_root);
    docker_cmd.stdout(std::process::Stdio::inherit());
    docker_cmd.stderr(std::process::Stdio::inherit());
    // CRITICAL: Stay in same process group - no exceptions
    #[cfg(unix)]
    {
        unsafe {
            docker_cmd.pre_exec(|| Ok(())); // Explicitly stay in same process group
        }
    }

    let status =
        spawn_and_wait_with_timeout(docker_cmd, "docker build", get_default_timeout("docker"))
            .await?;
    if !status.success() {
        anyhow::bail!("Docker build failed");
    }

    println!("{}", "✓ Docker container built successfully".green());

    // Push to GitHub Container Registry if requested
    if push {
        push_docker_image(&image_name, &commit_hash, &repo_owner).await?;
    }

    Ok(())
}

/// Push Docker image to GitHub Container Registry and make it public
async fn push_docker_image(image_name: &str, commit_hash: &str, repo_owner: &str) -> Result<()> {
    use std::process::Command as StdCommand;

    // Get GitHub token
    let github_token = std::env::var("GITHUB_TOKEN")
        .context("GITHUB_TOKEN environment variable not set. Create a GitHub Personal Access Token with 'write:packages' scope.")?;

    println!("{}", "Logging in to GitHub Container Registry...".yellow());

    // Login to ghcr.io
    let login_cmd = format!(
        "echo '{}' | docker login ghcr.io -u {} --password-stdin",
        github_token, repo_owner
    );
    let login_output = StdCommand::new("sh")
        .arg("-c")
        .arg(&login_cmd)
        .output()
        .context("Failed to execute docker login")?;

    if !login_output.status.success() {
        let stderr = String::from_utf8_lossy(&login_output.stderr);
        anyhow::bail!("Docker login failed: {}", stderr);
    }

    println!("{}", "✓ Logged in to GitHub Container Registry".green());

    // Push both tags
    let image_tag = format!("{}:{}", image_name, commit_hash);
    let image_latest = format!("{}:latest", image_name);

    println!("{}", format!("Pushing {}...", image_tag).yellow());
    let mut push_cmd = Command::new("docker");
    push_cmd.arg("push").arg(&image_tag);
    push_cmd.stdout(std::process::Stdio::inherit());
    push_cmd.stderr(std::process::Stdio::inherit());
    #[cfg(unix)]
    {
        unsafe {
            push_cmd.pre_exec(|| Ok(()));
        }
    }

    let status =
        spawn_and_wait_with_timeout(push_cmd, "docker push", get_default_timeout("docker")).await?;
    if !status.success() {
        anyhow::bail!("Failed to push Docker image with commit hash tag");
    }

    println!("{}", format!("Pushing {}...", image_latest).yellow());
    let mut push_latest_cmd = Command::new("docker");
    push_latest_cmd.arg("push").arg(&image_latest);
    push_latest_cmd.stdout(std::process::Stdio::inherit());
    push_latest_cmd.stderr(std::process::Stdio::inherit());
    #[cfg(unix)]
    {
        unsafe {
            push_latest_cmd.pre_exec(|| Ok(()));
        }
    }

    let status = spawn_and_wait_with_timeout(
        push_latest_cmd,
        "docker push latest",
        get_default_timeout("docker"),
    )
    .await?;
    if !status.success() {
        anyhow::bail!("Failed to push Docker image with latest tag");
    }

    println!("{}", "✓ Docker images pushed successfully".green());

    // Make the package public using GitHub API
    println!("{}", "Making package publicly accessible...".yellow());
    make_package_public(&repo_owner, "kepler", &github_token).await?;

    println!("{}", format!("✓ Image available at: {}", image_tag).green());
    println!(
        "{}",
        format!("✓ Latest available at: {}", image_latest).green()
    );

    Ok(())
}

/// Make GitHub Container Registry package public
async fn make_package_public(owner: &str, package_name: &str, token: &str) -> Result<()> {
    use reqwest::Client;

    let client = Client::new();
    let url = format!(
        "https://api.github.com/user/packages/container/{}/{}",
        owner, package_name
    );

    let response = client
        .patch(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .json(&serde_json::json!({
            "visibility": "public"
        }))
        .send()
        .await
        .context("Failed to make package public via GitHub API")?;

    if response.status().is_success() {
        println!("{}", "✓ Package is now publicly accessible".green());
        Ok(())
    } else {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        warn!(target: "build", status = %status, body = %body, "Failed to make package public");
        // Don't fail the build if making it public fails - the image is still pushed
        println!("{}", format!("⚠ Could not make package public (status: {}). You may need to make it public manually in GitHub.", status).yellow());
        Ok(())
    }
}

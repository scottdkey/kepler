// Cloud server build functions
use crate::commands::build::utils::{find_project_root, get_git_commit_hash, get_github_repo_info};
use crate::utils::{get_default_timeout, spawn_and_wait_with_timeout};
use anyhow::{Context, Result};
use colored::*;
use tokio::process::Command;

/// Build Docker container for kepler cloud server (API-only sync hub)
/// If push is true, also pushes to GitHub Container Registry
pub async fn build_cloud(push: bool) -> Result<()> {
    println!(
        "{}",
        "Building Docker container for kepler cloud server...".green()
    );

    let project_root = find_project_root()?;

    // Build the cloud server binary
    println!("{}", "Building cloud server binary...".yellow());
    let mut cargo_cmd = Command::new("cargo");
    cargo_cmd
        .arg("build")
        .arg("--release")
        .arg("--bin")
        .arg("kepler-cloud-server")
        .arg("--features")
        .arg("cloud-server")
        .arg("--no-default-features");
    cargo_cmd.current_dir(&project_root.join("src-tauri"));
    cargo_cmd.stdout(std::process::Stdio::inherit());
    cargo_cmd.stderr(std::process::Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            cargo_cmd.pre_exec(|| Ok(()));
        }
    }

    let status = spawn_and_wait_with_timeout(
        cargo_cmd,
        "cargo build cloud-server",
        get_default_timeout("build"),
    )
    .await?;

    if !status.success() {
        anyhow::bail!("Cloud server build failed");
    }

    // Get git commit hash
    let commit_hash = get_git_commit_hash(&project_root)?;
    println!("{}", format!("  Git commit: {}", commit_hash).cyan());

    // Get GitHub repository info
    let (repo_owner, _repo_name) = get_github_repo_info(&project_root)?;
    let image_name = format!("ghcr.io/{}/kepler-cloud", repo_owner);
    let image_tag = format!("{}:{}", image_name, commit_hash);
    let image_latest = format!("{}:latest", image_name);

    println!("{}", format!("  Image: {}", image_tag).cyan());
    println!("{}", format!("  Latest: {}", image_latest).cyan());

    // Create Dockerfile for cloud server
    let dockerfile_content = r#"# Cloud server Dockerfile (API-only sync hub)
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the cloud server binary
COPY target/release/kepler-cloud-server /app/kepler-cloud-server

# Create data directory for sync storage
RUN mkdir -p /data

# Expose API port (default 3000, configurable via KEPLER_API_PORT)
EXPOSE 3000

# Set environment variables
ENV KEPLER_API_PORT=3000
ENV KEPLER_UI_ENABLED=false
ENV RUST_LOG=info

# Run the cloud server
CMD ["/app/kepler-cloud-server"]
"#;

    let dockerfile_path = project_root.join("Dockerfile.cloud");
    std::fs::write(&dockerfile_path, dockerfile_content)
        .context("Failed to write Dockerfile.cloud")?;

    // Build Docker image with both tags
    println!("{}", "Building Docker image...".yellow());
    let mut docker_cmd = Command::new("docker");
    docker_cmd
        .arg("build")
        .arg("-t")
        .arg(&image_tag)
        .arg("-t")
        .arg(&image_latest)
        .arg("-f")
        .arg(&dockerfile_path)
        .arg(&project_root.join("src-tauri"));
    docker_cmd.current_dir(&project_root);
    docker_cmd.stdout(std::process::Stdio::inherit());
    docker_cmd.stderr(std::process::Stdio::inherit());

    #[cfg(unix)]
    {
        unsafe {
            docker_cmd.pre_exec(|| Ok(()));
        }
    }

    let status =
        spawn_and_wait_with_timeout(docker_cmd, "docker build", get_default_timeout("docker"))
            .await?;

    if !status.success() {
        anyhow::bail!("Docker build failed");
    }

    println!("{}", "✓ Docker container built successfully".green());

    // Push to registry if requested
    if push {
        push_docker_image(&image_name, &commit_hash, &repo_owner).await?;
    }

    Ok(())
}

/// Push Docker image to GitHub Container Registry and make it public
async fn push_docker_image(image_name: &str, commit_hash: &str, repo_owner: &str) -> Result<()> {
    println!(
        "{}",
        "Pushing Docker image to GitHub Container Registry...".yellow()
    );

    // Get GitHub token from 1Password
    let token = std::env::var("GITHUB_TOKEN").or_else(|_| {
        // Try to get from 1Password if not in env
        // This would need to be implemented based on your 1Password integration
        Err(std::env::VarError::NotPresent)
    })?;

    // Login to GitHub Container Registry
    let login_output = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!(
            "echo '{}' | docker login ghcr.io -u {} --password-stdin",
            token, repo_owner
        ))
        .output()
        .context("Failed to execute docker login")?;

    if !login_output.status.success() {
        let stderr = String::from_utf8_lossy(&login_output.stderr);
        anyhow::bail!("Docker login failed: {}", stderr);
    }

    // Push both tags
    let image_tag = format!("{}:{}", image_name, commit_hash);
    let image_latest = format!("{}:latest", image_name);

    for tag in [&image_tag, &image_latest] {
        let mut push_cmd = Command::new("docker");
        push_cmd.arg("push").arg(tag);
        push_cmd.current_dir(&find_project_root()?);
        push_cmd.stdout(std::process::Stdio::inherit());
        push_cmd.stderr(std::process::Stdio::inherit());

        #[cfg(unix)]
        {
            unsafe {
                push_cmd.pre_exec(|| Ok(()));
            }
        }

        let status =
            spawn_and_wait_with_timeout(push_cmd, "docker push", get_default_timeout("docker"))
                .await?;

        if !status.success() {
            anyhow::bail!("Failed to push Docker image with tag {}", tag);
        }
    }

    println!("{}", "✓ Docker image pushed successfully".green());
    Ok(())
}

// Build command handler
use crate::args::BuildTarget;
use crate::utils::{build_and_install, build_kepler};
use anyhow::{Context, Result};
use colored::*;
use std::path::PathBuf;
use tokio::process::Command;
use tracing::{info, warn};

pub async fn handle_build(
    target: Option<BuildTarget>,
    release: bool,
    install: bool,
    push: bool,
) -> Result<()> {
    match target {
        None => {
            // Default: build CLI
            if install {
                info!(target: "kepler", command = "build", install = true, "Building and installing kepler CLI");
                build_and_install().await?;
            } else {
                info!(target: "kepler", command = "build", "Building kepler CLI");
                println!("{}", "Building kepler CLI...".green());
                build_kepler().await?;
                println!("{}", "✓ CLI build complete".green());
            }
        }
        Some(BuildTarget::Docker) => {
            info!(target: "kepler", command = "build", target = "docker", push = push, "Building Docker container");
            build_docker(push).await?;
        }
        Some(BuildTarget::Ios) => {
            info!(target: "kepler", command = "build", target = "ios", release = release, "Building iOS app");
            build_ios(release).await?;
        }
        Some(BuildTarget::Windows) => {
            info!(target: "kepler", command = "build", target = "windows", release = release, "Building Windows binaries");
            build_windows(release).await?;
        }
        Some(BuildTarget::Linux) => {
            info!(target: "kepler", command = "build", target = "linux", release = release, "Building Linux binaries");
            build_linux(release).await?;
        }
        Some(BuildTarget::Mac) => {
            info!(target: "kepler", command = "build", target = "mac", release = release, "Building macOS binaries");
            build_mac(release).await?;
        }
        Some(BuildTarget::Android) => {
            info!(target: "kepler", command = "build", target = "android", release = release, "Building Android app");
            build_android(release).await?;
        }
    }

    // If --release flag is set and no specific target, build all application binaries
    if release && target.is_none() {
        info!(target: "kepler", command = "build", release = true, "Building all application binaries");
        build_all_apps().await?;
    }

    Ok(())
}

/// Build Docker container for kepler agent
/// If push is true, also pushes to GitHub Container Registry
async fn build_docker(push: bool) -> Result<()> {
    println!(
        "{}",
        "Building Docker container for kepler agent...".green()
    );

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

    let status = npm_cmd.status().await.context("Failed to run npm build")?;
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

    let status = docker_cmd
        .status()
        .await
        .context("Failed to run docker build")?;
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

/// Get git commit hash
fn get_git_commit_hash(project_root: &PathBuf) -> Result<String> {
    use std::process::Command as StdCommand;

    let output = StdCommand::new("git")
        .arg("rev-parse")
        .arg("--short")
        .arg("HEAD")
        .current_dir(project_root)
        .output()
        .context("Failed to get git commit hash. Make sure you're in a git repository.")?;

    if !output.status.success() {
        anyhow::bail!("Failed to get git commit hash");
    }

    let hash = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if hash.is_empty() {
        anyhow::bail!("Git commit hash is empty");
    }

    Ok(hash)
}

/// Get GitHub repository owner and name
fn get_github_repo_info(project_root: &PathBuf) -> Result<(String, String)> {
    use std::process::Command as StdCommand;

    // Try environment variable first
    if let Ok(repo) = std::env::var("GITHUB_REPOSITORY") {
        let parts: Vec<&str> = repo.split('/').collect();
        if parts.len() == 2 {
            return Ok((parts[0].to_string(), parts[1].to_string()));
        }
    }

    // Try to detect from git remote
    let output = StdCommand::new("git")
        .arg("remote")
        .arg("get-url")
        .arg("origin")
        .current_dir(project_root)
        .output()
        .context("Failed to get git remote URL")?;

    if !output.status.success() {
        anyhow::bail!("Failed to get git remote URL");
    }

    let url = String::from_utf8_lossy(&output.stdout);
    let url = url.trim();

    // Extract from git@github.com:owner/repo.git or https://github.com/owner/repo.git
    let repo_part = url
        .strip_prefix("git@github.com:")
        .or_else(|| url.strip_prefix("https://github.com/"))
        .or_else(|| url.strip_prefix("http://github.com/"))
        .context("Could not parse GitHub repository URL")?;

    let repo = repo_part.trim_end_matches(".git").trim();
    let parts: Vec<&str> = repo.split('/').collect();

    if parts.len() != 2 {
        anyhow::bail!("Invalid repository format. Expected 'owner/repo'");
    }

    Ok((parts[0].to_string(), parts[1].to_string()))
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

    let status = push_cmd
        .status()
        .await
        .context("Failed to push Docker image")?;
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

    let status = push_latest_cmd
        .status()
        .await
        .context("Failed to push Docker image")?;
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
        warn!(target: "kepler", status = %status, body = %body, "Failed to make package public");
        // Don't fail the build if making it public fails - the image is still pushed
        println!("{}", format!("⚠ Could not make package public (status: {}). You may need to make it public manually in GitHub.", status).yellow());
        Ok(())
    }
}

/// Build iOS app
async fn build_ios(release: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building iOS app ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;

    let mut cmd = Command::new("npm");
    cmd.arg("run").arg("tauri").arg("build");
    if release {
        cmd.arg("--").arg("--release");
    }
    cmd.arg("--").arg("--target").arg("aarch64-apple-ios");
    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());
    // CRITICAL: Stay in same process group - no exceptions
    #[cfg(unix)]
    {
        unsafe {
            cmd.pre_exec(|| Ok(())); // Explicitly stay in same process group
        }
    }

    let status = cmd.status().await.context("Failed to build iOS app")?;
    if !status.success() {
        anyhow::bail!("iOS build failed");
    }

    println!("{}", "✓ iOS app built successfully".green());
    Ok(())
}

/// Build Windows binaries
async fn build_windows(release: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building Windows binaries ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;

    let mut cmd = Command::new("npm");
    cmd.arg("run").arg("tauri").arg("build");
    if release {
        cmd.arg("--").arg("--release");
    }
    cmd.arg("--").arg("--target").arg("x86_64-pc-windows-msvc");
    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());

    let status = cmd
        .status()
        .await
        .context("Failed to build Windows binaries")?;
    if !status.success() {
        anyhow::bail!("Windows build failed");
    }

    println!("{}", "✓ Windows binaries built successfully".green());
    Ok(())
}

/// Build Linux binaries
async fn build_linux(release: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building Linux binaries ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;

    let mut cmd = Command::new("npm");
    cmd.arg("run").arg("tauri").arg("build");
    if release {
        cmd.arg("--").arg("--release");
    }
    cmd.arg("--")
        .arg("--target")
        .arg("x86_64-unknown-linux-gnu");
    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());

    let status = cmd
        .status()
        .await
        .context("Failed to build Linux binaries")?;
    if !status.success() {
        anyhow::bail!("Linux build failed");
    }

    println!("{}", "✓ Linux binaries built successfully".green());
    Ok(())
}

/// Build macOS binaries
async fn build_mac(release: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building macOS binaries ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;

    let mut cmd = Command::new("npm");
    cmd.arg("run").arg("tauri").arg("build");
    if release {
        cmd.arg("--").arg("--release");
    }
    cmd.arg("--").arg("--target").arg("x86_64-apple-darwin");
    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());

    let status = cmd
        .status()
        .await
        .context("Failed to build macOS binaries")?;
    if !status.success() {
        anyhow::bail!("macOS build failed");
    }

    println!("{}", "✓ macOS binaries built successfully".green());
    Ok(())
}

/// Build Android app
async fn build_android(release: bool) -> Result<()> {
    println!(
        "{}",
        format!(
            "Building Android app ({})...",
            if release { "release" } else { "debug" }
        )
        .green()
    );

    let project_root = find_project_root()?;

    let mut cmd = Command::new("npm");
    cmd.arg("run").arg("tauri").arg("build");
    if release {
        cmd.arg("--").arg("--release");
    }
    cmd.arg("--").arg("--target").arg("aarch64-linux-android");
    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());

    let status = cmd.status().await.context("Failed to build Android app")?;
    if !status.success() {
        anyhow::bail!("Android build failed");
    }

    println!("{}", "✓ Android app built successfully".green());
    Ok(())
}

/// Build all application binaries (all platforms)
async fn build_all_apps() -> Result<()> {
    println!(
        "{}",
        "Building all application binaries (release)...".green()
    );

    let project_root = find_project_root()?;

    let mut cmd = Command::new("npm");
    cmd.arg("run")
        .arg("tauri")
        .arg("build")
        .arg("--")
        .arg("--release");
    cmd.current_dir(&project_root);
    cmd.stdout(std::process::Stdio::inherit());
    cmd.stderr(std::process::Stdio::inherit());

    let status = cmd
        .status()
        .await
        .context("Failed to build all application binaries")?;
    if !status.success() {
        anyhow::bail!("Build all apps failed");
    }

    println!(
        "{}",
        "✓ All application binaries built successfully".green()
    );
    Ok(())
}

/// Find project root directory
fn find_project_root() -> Result<PathBuf> {
    let mut current = std::env::current_dir()?;

    loop {
        if current.join("src-tauri").exists()
            && current.join("src-tauri").join("Cargo.toml").exists()
        {
            return Ok(current);
        }

        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => break,
        }
    }

    anyhow::bail!("Could not find project root. Make sure you're in the kepler project directory.");
}

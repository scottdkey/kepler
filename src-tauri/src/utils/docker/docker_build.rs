// Generic Docker image build and push utilities
use anyhow::{Context, Result};
use colored::*;
use std::process::Command;

/// Build and push Docker image to GitHub Container Registry
/// 
/// This is a generic function that can be used by any service to build and push Docker images.
/// It automatically detects the repository from git or environment variables.
pub async fn build_and_push_docker_image() -> Result<String> {
    // Get GitHub repository from env or try to detect it
    let repo = std::env::var("GITHUB_REPOSITORY")
        .or_else(|_| {
            // Try to detect from git remote
            let output = Command::new("git")
                .args(&["remote", "get-url", "origin"])
                .output();
            
            if let Ok(output) = output {
                if output.status.success() {
                    let url = String::from_utf8_lossy(&output.stdout);
                    // Extract repo from git@github.com:user/repo.git or https://github.com/user/repo.git
                    if let Some(repo_part) = url
                        .trim()
                        .strip_prefix("git@github.com:")
                        .or_else(|| url.trim().strip_prefix("https://github.com/"))
                        .or_else(|| url.trim().strip_prefix("http://github.com/"))
                    {
                        let repo = repo_part.trim_end_matches(".git").trim();
                        return Ok(repo.to_string());
                    }
                }
            }
            Err(std::env::VarError::NotPresent)
        })
        .context("GITHUB_REPOSITORY not set and could not detect from git remote. Set GITHUB_REPOSITORY environment variable.")?;

    // Get branch/tag for image tag (default to 'main')
    let tag = std::env::var("GITHUB_REF_NAME")
        .or_else(|_| {
            // Try to get current git branch
            let output = Command::new("git")
                .args(&["rev-parse", "--abbrev-ref", "HEAD"])
                .output();
            
            if let Ok(output) = output {
                if output.status.success() {
                    let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if !branch.is_empty() {
                        return Ok(branch);
                    }
                }
            }
            Ok("main".to_string())
        })
        .unwrap_or_else(|_: std::env::VarError| "main".to_string());

    // Image name format: ghcr.io/owner/repo:tag
    let image_name = format!("ghcr.io/{}", repo);
    let image_tag = format!("{}:{}", image_name, tag);
    let image_latest = format!("{}:latest", image_name);

    println!("{}", format!("  Repository: {}", repo).cyan());
    println!("{}", format!("  Tag: {}", tag).cyan());
    println!("{}", format!("  Image: {}", image_tag).cyan());

    // Login to ghcr.io first (required before buildx push)
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        // Extract username from repo (first part before /)
        let username = repo.split('/').next().unwrap_or("USERNAME");
        
        println!("{}", "  Logging in to GitHub Container Registry...".yellow());
        
        // Use echo to pipe token to docker login
        let login_cmd = format!("echo '{}' | docker login ghcr.io -u {} --password-stdin", token, username);
        let login_output = Command::new("sh")
            .arg("-c")
            .arg(&login_cmd)
            .output()
            .context("Failed to execute docker login")?;
        
        if login_output.status.success() {
            println!("{}", "  ✓ Logged in to GitHub Container Registry".green());
        } else {
            let stderr = String::from_utf8_lossy(&login_output.stderr);
            eprintln!("{}", format!("  ⚠ Docker login failed: {}", stderr).yellow());
            eprintln!("{}", "  Please login manually: docker login ghcr.io".yellow());
            eprintln!("{}", "  Or create a GitHub Personal Access Token with 'write:packages' scope".yellow());
        }
    } else {
        // Check if already logged in
        let check_login = Command::new("docker")
            .args(&["info", "ghcr.io"])
            .output();
        
        let is_logged_in = check_login.is_ok() && check_login.as_ref().unwrap().status.success();
        
        if !is_logged_in {
            println!("{}", "  ⚠ Not logged in to GitHub Container Registry".yellow());
            println!("{}", "  Please login manually: docker login ghcr.io".yellow());
            println!("{}", "  Or set GITHUB_TOKEN environment variable for automatic login".yellow());
            println!();
            println!("{}", "  To create a token:".cyan());
            println!("{}", "    1. Go to https://github.com/settings/tokens".cyan());
            println!("{}", "    2. Generate new token (classic) with 'write:packages' scope".cyan());
            println!("{}", "    3. Export it: export GITHUB_TOKEN=your_token".cyan());
        }
    }

    // Setup buildx for multi-arch builds
    println!("{}", "  Setting up Docker buildx for multi-arch build...".yellow());
    
    // Check if buildx is available
    let buildx_check = Command::new("docker")
        .args(&["buildx", "version"])
        .output();
    
    if buildx_check.is_err() || !buildx_check.as_ref().unwrap().status.success() {
        anyhow::bail!("Docker buildx is required for multi-arch builds. Install it or update Docker Desktop.");
    }
    
    // Create or use buildx builder
    println!("{}", "  Ensuring buildx builder exists...".cyan());
    let builder_name = "kepler-multiarch";
    let builder_check = Command::new("docker")
        .args(&["buildx", "ls"])
        .output()
        .context("Failed to list buildx builders")?;
    
    let builder_exists = String::from_utf8_lossy(&builder_check.stdout)
        .contains(builder_name);
    
    if !builder_exists {
        println!("{}", format!("  Creating buildx builder: {}", builder_name).cyan());
        let create_builder = Command::new("docker")
            .args(&["buildx", "create", "--name", builder_name, "--use", "--bootstrap"])
            .status()
            .context("Failed to create buildx builder")?;
        
        if !create_builder.success() {
            anyhow::bail!("Failed to create buildx builder");
        }
    } else {
        // Use existing builder
        let use_builder = Command::new("docker")
            .args(&["buildx", "use", builder_name])
            .status();
        
        if use_builder.is_ok() && use_builder.as_ref().unwrap().success() {
            println!("{}", format!("  Using existing buildx builder: {}", builder_name).green());
        }
    }

    // Build multi-arch Docker image (linux/amd64 and linux/arm64)
    println!("{}", "  Building multi-arch Docker image (linux/amd64, linux/arm64)...".yellow());
    let build_status = Command::new("docker")
        .args(&[
            "buildx", "build",
            "--platform", "linux/amd64,linux/arm64",
            "--tag", &image_tag,
            "--tag", &image_latest,
            "--push",
            "."
        ])
        .status()
        .context("Failed to execute docker buildx build")?;

    if !build_status.success() {
        anyhow::bail!("Docker buildx build failed");
    }
    println!("{}", "  ✓ Multi-arch Docker image built and pushed".green());
    println!("{}", format!("  ✓ Pushed: {} (linux/amd64, linux/arm64)", image_tag).green());

    // Set KEPLER_DOCKER_IMAGE environment variable if not already set
    if std::env::var("KEPLER_DOCKER_IMAGE").is_err() {
        unsafe {
            std::env::set_var("KEPLER_DOCKER_IMAGE", &image_tag);
        }
    }

    Ok(image_tag)
}


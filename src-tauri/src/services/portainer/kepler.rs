use crate::config::Config;
use anyhow::{Context, Result};
use colored::*;

/// Deploy kepler app to servers via Portainer API
pub async fn deploy_kepler_via_portainer(
    config: &Config,
    target: &str,
    ui_enabled: bool,
) -> Result<()> {
    // Ensure environment variables are loaded (in case they weren't loaded by Config::load)
    crate::config::load_env_vars()
        .context("Failed to load environment variables from 1Password")?;

    // Get target servers
    let server_names: Vec<String> = if target == "all" {
        config.servers.clone()
    } else {
        vec![target.to_string()]
    };

    let portainer_api_key = std::env::var("PORTAINER_API_KEY")
        .context("PORTAINER_API_KEY must be set. Make sure it's in your 1Password item (field name: PORTAINER_API_KEY).")?;

    // Read compose file
    let compose_file = config
        .project_root
        .join("compose-files")
        .join("kepler-server-compose.yaml");

    if !compose_file.exists() {
        anyhow::bail!("Kepler compose file not found: {:?}", compose_file);
    }

    let mut compose_content =
        std::fs::read_to_string(&compose_file).context("Failed to read kepler compose file")?;

    // Set port from KEPLER_PORT or KEPLER_API_PORT env var, default to 14000
    let port = if let Ok(kepler_port) = std::env::var("KEPLER_PORT") {
        println!("{}", format!("  Using KEPLER_PORT: {}", kepler_port).cyan());
        kepler_port
    } else if let Ok(kepler_api_port) = std::env::var("KEPLER_API_PORT") {
        println!(
            "{}",
            format!("  Using KEPLER_API_PORT: {}", kepler_api_port).cyan()
        );
        kepler_api_port
    } else {
        println!(
            "{}",
            format!("  Using default port: 14000 (KEPLER_PORT and KEPLER_API_PORT not set)")
                .yellow()
        );
        "14000".to_string()
    };

    // Verify placeholder exists before replacement
    if !compose_content.contains("KEPLER_PORT") {
        anyhow::bail!("KEPLER_PORT not found in compose file. Make sure the compose file has the placeholder.");
    }

    compose_content = compose_content.replace("KEPLER_PORT", &port);

    // Verify replacement worked
    if compose_content.contains("KEPLER_PORT") {
        anyhow::bail!("Failed to replace KEPLER_PORT with port {}", port);
    }

    // Replace BASE_DOMAIN placeholder
    let base_domain = config.base_domain.clone();
    compose_content = compose_content.replace("BASE_DOMAIN_PLACEHOLDER", &base_domain);
    println!(
        "{}",
        format!("  Using base domain: {} for Traefik routing", base_domain).cyan()
    );

    // Replace Docker image configuration if KEPLER_DOCKER_IMAGE is set
    if let Ok(docker_image) = std::env::var("KEPLER_DOCKER_IMAGE") {
        println!(
            "{}",
            format!("  Using Docker image: {}", docker_image).cyan()
        );
        // Replace the build/image configuration with just the image
        compose_content = compose_content.replace(
            "${KEPLER_DOCKER_IMAGE:+image: ${KEPLER_DOCKER_IMAGE}}\n    ${KEPLER_DOCKER_IMAGE:-build: .}\n    ${KEPLER_DOCKER_IMAGE:-image: kepler:latest}",
            &format!("image: {}", docker_image)
        );
    } else {
        println!(
            "{}",
            "  Building Docker image from Dockerfile locally".yellow()
        );
        println!(
            "{}",
            "  ⚠ Note: Use --docker flag to build and push image to registry first".yellow()
        );
        // Keep the build configuration (build from Dockerfile)
    }

    // Set UI enabled/disabled
    let ui_value = if ui_enabled { "true" } else { "false" };
    compose_content = compose_content.replace(
        "KEPLER_UI_ENABLED=${KEPLER_UI_ENABLED:-true}",
        &format!("KEPLER_UI_ENABLED={}", ui_value),
    );

    // Deploy to each server
    for server_name in &server_names {
        println!(
            "{}",
            format!("Deploying kepler to {} via Portainer...", server_name).yellow()
        );

        // Get Portainer URL from the target server (not global PORTAINER_SERVER)
        // Each server should have its own Portainer instance accessible at <server_ip>:9000
        if !config.server_exists(server_name) {
            anyhow::bail!(
                "Target server ({}) is not in DOCKER_HOSTS list. Available: {:?}",
                server_name,
                config.servers
            );
        }

        // Construct Portainer URL from target server's IP
        let ip = config.get_local_ip(server_name).context(format!(
            "Cannot determine IP for target server: {}. Make sure {}_LOCAL_IP is set.",
            server_name,
            server_name.to_uppercase()
        ))?;

        let portainer_url = format!("http://{}:9000", ip);
        let client = crate::services::portainer::api::PortainerApiClient::new(
            &portainer_url,
            &portainer_api_key,
        )
        .await?;

        // Find endpoint for this server
        // Try to find by server name or FQDN
        let endpoint = match client.find_endpoint(server_name).await {
            Ok(Some(endpoint)) => endpoint,
            Ok(None) => {
                // List available endpoints for better error message
                let available = client.list_endpoint_names().await.unwrap_or_default();
                anyhow::bail!(
                    "No Portainer endpoint found for '{}'. Available endpoints: {}. Make sure the server is registered in Portainer.",
                    server_name,
                    if available.is_empty() {
                        "none".to_string()
                    } else {
                        available.join(", ")
                    }
                );
            }
            Err(e) => {
                anyhow::bail!(
                    "Failed to find Portainer endpoint for {}: {}",
                    server_name,
                    e
                );
            }
        };

        println!(
            "{}",
            format!("  Found endpoint: {} (ID: {})", endpoint.name, endpoint.id).cyan()
        );

        // Prepare compose for Unraid/non-Unraid before deploying
        // Parse compose as YAML to modify for server type
        let mut compose: serde_yaml::Value = serde_yaml::from_str(&compose_content)
            .context("Failed to parse kepler compose file")?;

        // Check if this is an Unraid server
        let is_unraid = config.is_unraid(server_name);

        if is_unraid {
            // For Unraid, ensure br0 network is configured with correct IP
            let kepler_ip = config
                .get_local_ip(server_name)
                .unwrap_or_else(|| "10.10.10.10".to_string());
            crate::utils::docker::prepare_unraid_compose_yaml(
                &mut compose,
                &kepler_ip,
                Some(&["traefik_network"]),
                None,
            )?;
        } else {
            // For non-Unraid, remove br0 network and use traefik_network
            crate::utils::docker::prepare_non_unraid_compose_yaml(&mut compose, "traefik_network")?;
        }

        // Serialize back to string
        let final_compose_content =
            serde_yaml::to_string(&compose).context("Failed to serialize kepler compose file")?;

        // Deploy stack
        let stack_name = format!("kepler-{}", server_name);
        match client
            .deploy_stack(endpoint.id, &stack_name, &final_compose_content)
            .await
        {
            Ok(stack_id) => {
                println!(
                    "{}",
                    format!(
                        "  ✓ Kepler deployed to {} via Portainer (Stack ID: {}, UI: {})",
                        server_name, stack_id, ui_enabled
                    )
                    .green()
                );
                continue; // Success, move to next server
            }
            Err(e) => {
                eprintln!(
                    "{}",
                    format!("  ⚠ Portainer API deployment failed: {}", e).yellow()
                );
                eprintln!("{}", "  Falling back to SSH-based deployment...".yellow());
                // Fall through to SSH-based deployment
            }
        }
    }

    // Fallback: Deploy via SSH using docker compose
    println!(
        "{}",
        format!("Deploying kepler to {} via SSH...", target).yellow()
    );

    let deploy_servers: Vec<String> = if target == "all" {
        config.servers.clone()
    } else {
        vec![target.to_string()]
    };

    for server_name in &deploy_servers {
        let ctx = crate::utils::deployment::prepare_server_deployment(config, server_name)
            .await
            .context(format!("Failed to prepare deployment for {}", server_name))?;

        // Prepare compose for Unraid/non-Unraid before deploying
        // Parse compose as YAML to modify for server type
        let mut compose: serde_yaml::Value = serde_yaml::from_str(&compose_content)
            .context("Failed to parse kepler compose file")?;

        // Check if this is an Unraid server
        let is_unraid = config.is_unraid(server_name)
            || crate::services::traefik::network::check_is_unraid(&ctx.ssh)
                .await
                .unwrap_or(false);

        if is_unraid {
            // For Unraid, ensure br0 network is configured with correct IP
            let kepler_ip = config
                .get_local_ip(server_name)
                .unwrap_or_else(|| "10.10.10.10".to_string());
            crate::utils::docker::prepare_unraid_compose_yaml(
                &mut compose,
                &kepler_ip,
                Some(&["traefik_network"]),
                None,
            )?;
        } else {
            // For non-Unraid, remove br0 network and use traefik_network
            crate::utils::docker::prepare_non_unraid_compose_yaml(&mut compose, "traefik_network")?;
        }

        // Serialize back to string
        let final_compose_content =
            serde_yaml::to_string(&compose).context("Failed to serialize kepler compose file")?;

        // CRITICAL: Remove ALL old compose files that might exist
        // This ensures we're not using stale compose files with incorrect labels
        println!("{}", "  Removing any old compose files...".cyan());

        // Remove from Portainer stack directories
        let cleanup_compose_locations = vec![
            "/data/compose",
            "/mnt/user/appdata/portainer/data/compose",
            "/var/lib/docker/volumes/portainer_data/_data/compose",
        ];
        for location in &cleanup_compose_locations {
            // Find and remove any kepler-related stack directories
            let cleanup_cmd = format!(
                r#"find {} -type d -name '*kepler*' 2>/dev/null | while read dir; do [ -n "$dir" ] && rm -rf "$dir" 2>/dev/null && echo "removed $dir" || true; done"#,
                location
            );
            let _ = ctx.ssh.execute(&cleanup_cmd);

            // Also remove any docker-compose.yml files in kepler directories
            let cleanup_files_cmd = format!(
                r#"find {} -type f -name 'docker-compose.yml' -path '*kepler*' 2>/dev/null | while read file; do [ -n "$file" ] && rm -f "$file" 2>/dev/null && echo "removed $file" || true; done"#,
                location
            );
            let _ = ctx.ssh.execute(&cleanup_files_cmd);
        }

        // Write compose file to server using SSH heredoc (this will overwrite any existing file)
        let compose_file = format!("/tmp/kepler-{}.yaml", server_name);

        // Remove old compose file from /tmp first to ensure clean state
        let remove_old_cmd = format!("rm -f {}", compose_file);
        let _ = ctx.ssh.execute(&remove_old_cmd);

        // Also remove any other kepler compose files from /tmp
        let remove_all_kepler_cmd = r#"rm -f /tmp/kepler-*.yaml 2>/dev/null || true"#;
        let _ = ctx.ssh.execute(remove_all_kepler_cmd);

        let write_cmd = format!(
            "cat > {} << 'KEPLER_EOF'\n{}\nKEPLER_EOF",
            compose_file, final_compose_content
        );
        ctx.ssh
            .execute_success(&write_cmd)
            .context("Failed to write compose file to server")?;

        // Verify the file was written correctly
        let verify_cmd = format!(
            "test -f {} && echo 'exists' || echo 'missing'",
            compose_file
        );
        let verify_output = ctx.ssh.execute(&verify_cmd)?;
        let verify_stdout = String::from_utf8_lossy(&verify_output.stdout);
        if !verify_stdout.trim().contains("exists") {
            anyhow::bail!(
                "Failed to verify compose file was written: {}",
                compose_file
            );
        }

        // Check if we need to login to ghcr.io for Docker image pull
        if let Ok(docker_image) = std::env::var("KEPLER_DOCKER_IMAGE") {
            if docker_image.starts_with("ghcr.io/") {
                println!(
                    "{}",
                    "  Setting up Docker registry authentication for ghcr.io...".cyan()
                );

                // Try to get GITHUB_TOKEN from environment (loaded from 1Password)
                if let Ok(github_token) = std::env::var("GITHUB_TOKEN") {
                    // Extract username from image path (ghcr.io/username/repo:tag)
                    let username = docker_image
                        .strip_prefix("ghcr.io/")
                        .and_then(|s| s.split('/').next())
                        .unwrap_or("USERNAME");

                    println!(
                        "{}",
                        format!(
                            "  Logging in to GitHub Container Registry on server as {}...",
                            username
                        )
                        .yellow()
                    );

                    // Login to ghcr.io on the server
                    // Use heredoc to avoid shell escaping issues with the token
                    let login_cmd = format!(
                        "echo '{}' | docker login ghcr.io -u {} --password-stdin 2>&1",
                        github_token, username
                    );

                    let login_output = ctx.ssh.execute(&login_cmd)?;
                    let login_stdout = String::from_utf8_lossy(&login_output.stdout);
                    let login_stderr = String::from_utf8_lossy(&login_output.stderr);

                    if login_output.status.success() {
                        println!(
                            "{}",
                            "  ✓ Logged in to GitHub Container Registry on server".green()
                        );
                    } else {
                        // Check if already logged in (error might be "already logged in")
                        if login_stdout.contains("already logged in")
                            || login_stderr.contains("already logged in")
                        {
                            println!(
                                "{}",
                                "  ✓ Already logged in to GitHub Container Registry".green()
                            );
                        } else {
                            eprintln!("{}", format!("  ⚠ Docker login failed on server").yellow());
                            eprintln!("{}", format!("  stdout: {}", login_stdout).yellow());
                            eprintln!("{}", format!("  stderr: {}", login_stderr).yellow());
                            eprintln!(
                                "{}",
                                "  Continuing deployment (may fail if image is private)..."
                                    .yellow()
                            );
                        }
                    }
                } else {
                    println!(
                        "{}",
                        "  ⚠ GITHUB_TOKEN not set - server may not be able to pull private image"
                            .yellow()
                    );
                    println!(
                        "{}",
                        "  Run 'kepler setup github' to configure GitHub token".yellow()
                    );
                }
            }
        }

        // Stop existing container first to ensure ports are released
        // Then use compose up with --force-recreate to update the deployment
        println!(
            "{}",
            "  Stopping existing kepler container (if any)...".yellow()
        );

        // Use explicit project name to avoid conflicts with old Portainer stacks
        let project_name = format!("kepler-{}", server_name);

        // First, stop and remove containers from any old project/stack with the same name
        let stop_old_cmd = format!(
            r#"docker ps -a --filter 'label=com.docker.compose.project={}' --format '{{.Names}}' | while read name; do [ -n "$name" ] && docker stop "$name" 2>/dev/null || true; docker rm -f "$name" 2>/dev/null || true; done"#,
            project_name
        );
        let _ = ctx.ssh.execute(&stop_old_cmd);

        // Also stop using compose down with explicit project name
        let _ = ctx
            .container_manager
            .compose_down(&ctx.compose_cmd, &compose_file)
            .await; // Ignore errors if container doesn't exist

        // Clean up any old traefik-kepler containers with incorrect labels
        // Clean up containers that start with "traefik-kepler" (Portainer creates containers with hash suffixes)
        let cleanup_kepler_cmd = r#"docker ps -a --format '{{.Names}} {{.ID}}' | grep '^traefik-kepler' | awk '{print $2}' | while read id; do [ -n "$id" ] && docker stop "$id" 2>/dev/null; docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ctx.ssh.execute(cleanup_kepler_cmd);
        // Also try the exact name filter as fallback
        let cleanup_kepler_cmd2 = r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.ID}}' | while read id; do [ -n "$id" ] && docker stop "$id" 2>/dev/null; docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ctx.ssh.execute(cleanup_kepler_cmd2);

        // Wait a moment for ports to be fully released
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

        // docker compose up with --force-recreate will recreate containers with updated config
        println!("{}", "  Deploying kepler container...".cyan());
        ctx.container_manager
            .compose_up(&ctx.compose_cmd, &compose_file, None)
            .await
            .context("Failed to deploy kepler via docker compose")?;

        println!(
            "{}",
            format!(
                "  ✓ Kepler deployed to {} via SSH (UI: {})",
                server_name, ui_enabled
            )
            .green()
        );
    }

    println!("{}", "✓ Kepler deployed successfully".green());
    Ok(())
}

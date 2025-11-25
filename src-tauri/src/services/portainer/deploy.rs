use crate::config::Config;
use crate::utils::docker::ContainerManager;
use crate::utils::{cleanup_ssh, prepare_multi_server_deployment};
use anyhow::{Context, Result};
use colored::*;

/// Deploy Portainer (host and agents)
/// - If server is Some: deploy host and agent to that server
/// - If server is None: deploy host to PORTAINER_SERVER (from env), agents to all servers
pub async fn deploy_portainer(config: &Config, server: Option<&str>) -> Result<()> {
    // Ensure environment variables are loaded (refresh from 1Password)
    crate::config::load_env_vars()
        .context("Failed to load environment variables from 1Password")?;

    if let Some(server_name) = server {
        // Deploy host and agent to specific server
        println!(
            "{}",
            format!("Deploying Portainer host and agent to {}...", server_name).yellow()
        );

        // Deploy host
        deploy_host_to_server(config, server_name).await?;

        // Deploy agent
        deploy_agent(config, server_name).await?;

        println!(
            "{}",
            format!("✓ Portainer (host + agent) deployed to {}", server_name).green()
        );
    } else {
        // Get Portainer server from PORTAINER_SERVER env var
        let host_server = std::env::var("PORTAINER_SERVER")
            .or_else(|_| {
                config
                    .portainer_host
                    .as_ref()
                    .map(|s| s.clone())
                    .ok_or_else(|| anyhow::anyhow!("PORTAINER_SERVER not set"))
            })
            .or_else(|_| {
                if !config.servers.is_empty() {
                    Ok(config.servers[0].clone())
                } else {
                    anyhow::bail!(
                        "PORTAINER_SERVER must be set or at least one server must be configured"
                    );
                }
            })
            .context(
                "PORTAINER_SERVER environment variable is not set.\n\
                To fix this:\n\
                - Set PORTAINER_SERVER in Cargo.toml [package.metadata.kepler.portainer] or as an environment variable\n\
                - CI/CD: Add PORTAINER_SERVER as a repository variable in GitHub\n\
                - 1Password: Add PORTAINER_SERVER to your 1Password item\n\
                - PORTAINER_SERVER must be one of the servers in your DOCKER_HOSTS list\n\
                Example: PORTAINER_SERVER=willow",
            )?;

        if !config.server_exists(&host_server) {
            anyhow::bail!(
                "PORTAINER_SERVER ({}) is not in DOCKER_HOSTS list. Available: {:?}",
                host_server,
                config.servers
            );
        }

        println!(
            "{}",
            format!("Deploying Portainer host to {}...", host_server).yellow()
        );

        // Deploy host to determined server
        deploy_host_to_server(config, &host_server).await?;

        println!(
            "{}",
            format!("Deploying Portainer agents to all servers...").yellow()
        );

        // Deploy agents to all servers
        deploy_agent(config, "all").await?;

        println!(
            "{}",
            format!(
                "✓ Portainer host deployed to {}, agents deployed to all servers",
                host_server
            )
            .green()
        );
    }

    Ok(())
}

/// Deploy Portainer agent to specified server(s)
pub async fn deploy_agent(config: &Config, target: &str) -> Result<()> {
    let contexts = prepare_multi_server_deployment(config, target).await?;

    for ctx in &contexts {
        println!(
            "{}",
            format!("Deploying to {}...", ctx.server_name).yellow()
        );
        deploy_agent_to_server(
            &ctx.container_manager,
            &ctx.ssh,
            &ctx.compose_cmd,
            &ctx.server_name,
        )
        .await?;
    }

    // Cleanup SSH keys (use first context's key)
    if let Some(ctx) = contexts.first() {
        cleanup_ssh(&ctx.ssh_key, config)?;
    }
    println!("{}", "✓ Portainer agent deployed successfully".green());
    Ok(())
}

pub async fn deploy_agent_to_server(
    container_manager: &ContainerManager,
    ssh: &crate::utils::SshClient,
    compose_cmd: &crate::utils::docker::DockerComposeCommand,
    hostname: &str,
) -> Result<()> {
    println!(
        "{}",
        format!("  Deploying Portainer agent on {}...", hostname).yellow()
    );

    // Check if compose file exists locally
    let compose_file = std::path::PathBuf::from("compose-files/portainer-agent-compose.yaml");
    if !compose_file.exists() {
        anyhow::bail!("Portainer agent compose file not found: {:?}", compose_file);
    }

    // Copy compose file to server
    ssh.copy_file(&compose_file, "/tmp/portainer-agent-compose.yaml")?;

    // Stop and remove existing agent
    println!("{}", "  Stopping existing agent (if any)...".yellow());
    let _ = container_manager
        .compose_down(compose_cmd, "/tmp/portainer-agent-compose.yaml")
        .await;

    // Deploy new agent using compose
    println!("{}", "  Starting Portainer agent...".yellow());
    container_manager
        .compose_up(compose_cmd, "/tmp/portainer-agent-compose.yaml", None)
        .await?;

    println!(
        "{}",
        format!("  ✓ Portainer agent deployed on {}", hostname).green()
    );
    Ok(())
}

/// Deploy Portainer host to a specific server
pub async fn deploy_host_to_server(config: &Config, server_name: &str) -> Result<()> {
    println!(
        "{}",
        format!("Deploying Portainer Host to {}...", server_name).green()
    );

    let ctx = crate::utils::prepare_server_deployment(config, server_name).await?;
    let container_manager = &ctx.container_manager;
    let ssh = &ctx.ssh;
    let compose_cmd = ctx.compose_cmd.clone();

    // Check if compose file exists locally
    let compose_file = config
        .project_root
        .join("compose-files")
        .join("portainer-host-compose.yaml");

    if compose_file.exists() {
        // Read and modify compose file based on server type
        let compose_content = std::fs::read_to_string(&compose_file)
            .context("Failed to read portainer host compose file")?;

        let mut compose: serde_yaml::Value = serde_yaml::from_str(&compose_content)
            .context("Failed to parse portainer host compose file")?;

        // Check if this is an Unraid server
        let is_unraid = config.is_unraid(server_name)
            || crate::services::traefik::network::check_is_unraid(ssh)
                .await
                .unwrap_or(false);

        if is_unraid {
            // For Unraid, ensure br0 network is configured
            let portainer_ip = config
                .get_local_ip(server_name)
                .unwrap_or_else(|| "10.10.10.210".to_string());
            crate::utils::docker::prepare_unraid_compose_yaml(
                &mut compose,
                &portainer_ip,
                Some(&["traefik_network"]),
                None,
            )?;
        } else {
            // For non-Unraid, remove br0 network and use traefik_network
            crate::utils::docker::prepare_non_unraid_compose_yaml(&mut compose, "traefik_network")?;
        }

        // Write modified compose to temp file locally, then copy to server
        let temp_compose = std::env::temp_dir().join("portainer-host-compose-temp.yaml");
        let compose_yaml = serde_yaml::to_string(&compose)
            .context("Failed to serialize portainer host compose file")?;
        std::fs::write(&temp_compose, &compose_yaml)
            .context("Failed to write compose file to temp location")?;

        // Copy modified compose file to server
        ssh.copy_file(&temp_compose, "/tmp/portainer-host-compose.yaml")?;
        let _ = std::fs::remove_file(&temp_compose); // Clean up local temp file

        // Stop existing container first to ensure ports are released
        println!(
            "{}",
            "  Stopping existing portainer container (if any)...".yellow()
        );

        // Try multiple methods to ensure container is stopped
        // 1. Stop via compose (if it was deployed via compose)
        let _ = container_manager
            .compose_down(&compose_cmd, "/tmp/portainer-host-compose.yaml")
            .await;

        // 2. Stop/remove standalone container (if it was deployed without compose)
        let _ = container_manager
            .stop_and_remove_container("portainer")
            .await;

        // 3. Force stop via docker command as fallback
        let force_stop_cmd =
            "docker stop portainer 2>/dev/null || true; docker rm portainer 2>/dev/null || true";
        let _ = ssh.execute(force_stop_cmd);

        // 4. Clean up any temporary portainer containers (portainer-tmp-*)
        // Use a more portable approach that works on all systems
        let cleanup_tmp_cmd = r#"docker ps -a --filter 'name=portainer-tmp' --format '{{.ID}}' | while read id; do [ -n "$id" ] && docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ssh.execute(cleanup_tmp_cmd);

        // 5. Clean up any old traefik-kepler containers with incorrect labels
        // Clean up containers that start with "traefik-kepler" (Portainer creates containers with hash suffixes)
        let cleanup_kepler_cmd = r#"docker ps -a --format '{{.Names}} {{.ID}}' | grep '^traefik-kepler' | awk '{print $2}' | while read id; do [ -n "$id" ] && docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ssh.execute(cleanup_kepler_cmd);
        // Also try the exact name filter as fallback
        let cleanup_kepler_cmd2 = r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.ID}}' | while read id; do [ -n "$id" ] && docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ssh.execute(cleanup_kepler_cmd2);

        // Wait for ports to be fully released
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        // Verify container is actually stopped
        let check_cmd =
            "docker ps -a --filter name=portainer --format '{{.Status}}' || echo 'not_running'";
        let check_output = ssh.execute(check_cmd)?;
        let check_stdout = String::from_utf8_lossy(&check_output.stdout);
        if !check_stdout.trim().is_empty()
            && !check_stdout.contains("not_running")
            && !check_stdout.contains("Exited")
        {
            println!(
                "{}",
                "  ⚠ Portainer container may still be running, waiting longer...".yellow()
            );
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }

        // Now start the container with updated config
        // No need for --force-recreate since we've stopped it explicitly
        container_manager
            .compose_up(&compose_cmd, "/tmp/portainer-host-compose.yaml", None)
            .await?;
        println!(
            "{}",
            format!("  ✓ Portainer host deployed to {}", server_name).green()
        );
    } else {
        println!(
            "{}",
            "  ⚠ Portainer host compose file not found, using default deployment".yellow()
        );
        // Deploy using default Portainer host image via ContainerManager
        let _ = container_manager
            .stop_and_remove_container("portainer")
            .await;

        container_manager
            .run_container(
                "portainer",
                "portainer/portainer-ce:latest",
                &[
                    "--restart=always",
                    "-p",
                    "9000:9000",
                    "-p",
                    "9443:9443",
                    "-v",
                    "/var/run/docker.sock:/var/run/docker.sock:ro",
                    "-v",
                    "portainer_data:/data",
                ],
            )
            .await?;

        println!(
            "{}",
            format!("  ✓ Portainer host deployed to {}", server_name).green()
        );
    }

    cleanup_ssh(&ctx.ssh_key, config)?;
    Ok(())
}

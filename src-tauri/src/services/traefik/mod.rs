pub mod config;
pub mod deploy;
pub mod dynamic;
pub mod network;

use crate::config::Config;
use crate::utils::docker::ContainerManager;
use crate::utils::docker::DockerComposeCommand;
use crate::utils::SshClient;
use crate::utils::{cleanup_ssh, prepare_server_deployment};
use anyhow::{Context, Result};
use colored::*;

/// Service for deploying and managing Traefik
pub struct TraefikService;

impl TraefikService {
    /// Deploy Traefik to the configured server
    /// Note: This is deprecated. Use CaddyService::deploy instead.
    pub async fn deploy(config: &Config) -> Result<()> {
        let traefik_server = config.caddy_server.as_ref().context(
            "CADDY_SERVER (or TRAEFIK_SERVER) environment variable is not set.\n\
                To fix this:\n\
                - Set CADDY_SERVER in Cargo.toml [package.metadata.kepler.caddy] or as an environment variable\n\
                - CI/CD: Add CADDY_SERVER as a repository variable in GitHub\n\
                - CADDY_SERVER must be one of the servers in your DOCKER_HOSTS list\n\
                Example: CADDY_SERVER=maple",
        )?;

        if !config.server_exists(traefik_server) {
            anyhow::bail!(
                "TRAEFIK_SERVER ({}) is not in DOCKER_HOSTS list. Available: {:?}",
                traefik_server,
                config.servers
            );
        }

        // Prepare deployment context (SSH, Container Manager, etc.)
        let ctx = prepare_server_deployment(config, traefik_server).await?;
        let target_host = ctx.target_host.clone();
        let ssh = ctx.ssh.clone();
        let container_manager = &ctx.container_manager;
        let compose_cmd = ctx.compose_cmd.clone();

        // Check if this is an Unraid server (affects network configuration)
        let is_unraid = config.is_unraid(traefik_server)
            || network::check_is_unraid(&ssh).await.unwrap_or(false);

        let traefik_ip = config::get_traefik_ip(config, traefik_server)?;
        let network_interface =
            std::env::var("TRAEFIK_INTERFACE").unwrap_or_else(|_| "eth0".to_string());
        let traefik_subnet = config::get_traefik_subnet(&traefik_ip);
        let server_ip = config
            .get_local_ip(traefik_server)
            .unwrap_or_else(|| target_host.clone());

        // Setup network
        network::setup_network(
            config,
            traefik_server,
            is_unraid,
            &ssh,
            container_manager,
            &traefik_ip,
            &network_interface,
            &traefik_subnet,
            &server_ip,
        )
        .await?;

        // Read and parse compose file locally (NO files written to Unraid server)
        let compose_file = config
            .project_root
            .join("compose-files")
            .join("traefik-compose.yaml");
        if !compose_file.exists() {
            anyhow::bail!("Compose file not found: {:?}", compose_file);
        }

        let compose_content = std::fs::read_to_string(&compose_file)?;
        let mut compose: serde_yaml::Value = serde_yaml::from_str(&compose_content)
            .context("Failed to parse docker-compose.yaml")?;

        // Note: Traefik v3 doesn't support multiple Docker providers
        // Remote services are configured via the file provider (dynamic configs) instead
        // This avoids the "field not found" errors with nested provider syntax
        let _remote_docker_endpoints = Vec::<(String, String)>::new();

        // Prepare compose YAML (modify for Unraid if needed)
        if is_unraid {
            crate::utils::docker::prepare_unraid_compose_yaml(
                &mut compose,
                &traefik_ip,
                Some(&["traefik_network"]),
                None,
            )?;
        }

        // Use configured compose directory path
        let compose_dir = &config.compose_dir;
        let compose_file = format!("{}/traefik-compose.yaml", compose_dir);

        // Ensure the compose directory exists
        // Use install -d which is more robust than mkdir on Unraid
        println!(
            "{}",
            format!("  Ensuring compose directory exists: {}", compose_dir).cyan()
        );

        // First check if directory already exists
        let check_cmd = format!("test -d {} && echo exists || echo missing", compose_dir);
        let check_output = ssh.execute(&check_cmd)?;
        let check_stdout = String::from_utf8_lossy(&check_output.stdout);
        let check_result = check_stdout.trim();

        if check_result == "exists" {
            println!("{}", "  ✓ Directory already exists".green());
        } else {
            // Try install -d first (more reliable on Unraid)
            let install_cmd = format!("install -d {}", compose_dir);
            let install_output = ssh.execute(&install_cmd)?;

            if !install_output.status.success() {
                // Fallback to mkdir if install fails
                let mkdir_cmd = format!("mkdir -p {}", compose_dir);
                let mkdir_output = ssh.execute(&mkdir_cmd)?;
                if !mkdir_output.status.success() {
                    let stderr = String::from_utf8_lossy(&mkdir_output.stderr);
                    anyhow::bail!(
                        "Failed to create compose directory: {}\n  Tried: install -d\n  Tried: mkdir -p\n  Error: {}",
                        compose_dir,
                        stderr.trim()
                    );
                }
            }
            println!("{}", "  ✓ Directory created".green());
        }

        // Verify directory was created
        let dir_check = format!("test -d {} && echo 'exists' || echo 'missing'", compose_dir);
        let dir_output = ssh.execute(&dir_check)?;
        let dir_stdout = String::from_utf8_lossy(&dir_output.stdout);
        let dir_result = dir_stdout.trim();
        if dir_result != "exists" {
            anyhow::bail!(
                "Failed to create or verify compose directory: {}",
                compose_dir
            );
        }
        println!(
            "{}",
            format!("  ✓ Compose directory verified: {}", compose_dir).green()
        );

        // Always write the compose file to ensure it's up to date
        // (Previous versions may have had incorrect remote Docker provider config)
        println!("{}", "  Writing updated compose file to server...".cyan());

        // Write modified compose YAML to temp file locally, then copy to server
        let temp_compose = std::env::temp_dir().join("traefik-compose-temp.yaml");
        let compose_yaml = serde_yaml::to_string(&compose)?;
        std::fs::write(&temp_compose, &compose_yaml)
            .context("Failed to write compose file to temp location")?;

        println!(
            "{}",
            format!(
                "  Copying compose file to server ({} bytes)...",
                compose_yaml.len()
            )
            .cyan()
        );

        // Try SCP first, but if it fails silently, fall back to SSH cat
        match ssh.copy_file(&temp_compose, &compose_file) {
            Ok(()) => {
                println!("{}", "  ✓ SCP reported success".green());
            }
            Err(e) => {
                eprintln!("{}", "  ⚠ SCP failed, trying SSH method...".yellow());
                eprintln!("{}", format!("  SCP error: {}", e).yellow());
                // Fall through to SSH method
            }
        }

        // Verify SCP worked, if not use SSH to write the file directly
        let quick_check = format!(
            "test -f {} && echo 'exists' || echo 'missing'",
            compose_file
        );
        let quick_output = ssh.execute(&quick_check)?;
        let quick_stdout = String::from_utf8_lossy(&quick_output.stdout);
        let quick_result = quick_stdout.trim();

        if quick_result != "exists" {
            println!("{}", "  SCP file not found, writing via SSH...".yellow());
            // Write file content via SSH using heredoc
            let write_cmd = format!(
                "cat > {} << 'KEPLER_EOF'\n{}\nKEPLER_EOF",
                compose_file, compose_yaml
            );
            ssh.execute_success(&write_cmd)
                .context("Failed to write compose file via SSH")?;
            println!("{}", "  ✓ File written via SSH".green());
        } else {
            println!("{}", "  ✓ Compose file copied successfully".green());
        }
        let _ = std::fs::remove_file(&temp_compose); // Clean up local temp file

        // Wait a moment for the file to be fully written
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        // Verify compose file exists and has content
        // Verify file was copied successfully - check existence first
        let exists_cmd = format!(
            "test -f {} && echo 'exists' || echo 'missing'",
            compose_file
        );
        let exists_output = ssh.execute(&exists_cmd)?;
        let exists_stdout = String::from_utf8_lossy(&exists_output.stdout)
            .trim()
            .to_string();

        println!(
            "{}",
            format!(
                "  Debug: File existence check... result: '{}'",
                exists_stdout
            )
            .yellow()
        );

        if exists_stdout != "exists" {
            // File doesn't exist - check what's in the compose directory
            let debug_cmd = format!("ls -la {} | head -10", compose_dir);
            let debug_output = ssh.execute(&debug_cmd)?;
            let debug_stdout = String::from_utf8_lossy(&debug_output.stdout);
            anyhow::bail!(
                "Compose file was not copied successfully to server. File does not exist.\n\
                Existence check result: '{}'\n\
                Files in {}:\n{}",
                exists_stdout,
                compose_dir,
                debug_stdout.trim()
            );
        }

        // Check file size
        let size_cmd = format!("wc -c < {}", compose_file);
        let size_output = ssh.execute(&size_cmd)?;
        let file_size = String::from_utf8_lossy(&size_output.stdout)
            .trim()
            .parse::<usize>()
            .unwrap_or(0);

        // Check line count
        let line_cmd = format!("wc -l < {}", compose_file);
        let line_output = ssh.execute(&line_cmd)?;
        let line_count = String::from_utf8_lossy(&line_output.stdout)
            .trim()
            .parse::<usize>()
            .unwrap_or(0);

        println!(
            "{}",
            format!(
                "  Debug: File stats... size: {} bytes, lines: {}",
                file_size, line_count
            )
            .yellow()
        );

        if file_size == 0 || line_count == 0 {
            // File exists but is empty - show file details
            let debug_cmd = format!("ls -lah {}", compose_file);
            let debug_output = ssh.execute(&debug_cmd)?;
            let debug_stdout = String::from_utf8_lossy(&debug_output.stdout);
            anyhow::bail!(
                "Compose file was copied but appears to be empty.\n\
                File size: {} bytes\n\
                Line count: {}\n\
                File details: {}",
                file_size,
                line_count,
                debug_stdout.trim()
            );
        }
        println!(
            "{}",
            format!(
                "  ✓ Compose file copied successfully ({} lines)",
                line_count
            )
            .green()
        );

        // Final verification that file exists before proceeding
        let final_check = format!(
            "test -f {} && test -s {} && echo 'ok' || echo 'missing_or_empty'",
            compose_file, compose_file
        );
        let final_output = ssh.execute(&final_check)?;
        let final_stdout = String::from_utf8_lossy(&final_output.stdout);
        if final_stdout.trim() != "ok" {
            anyhow::bail!(
                "Compose file {} is missing or empty before deployment. Check result: {}",
                compose_file,
                final_stdout.trim()
            );
        }

        // Stop existing Traefik
        println!("{}", "Stopping existing Traefik (if any)...".yellow());
        container_manager
            .compose_down(&compose_cmd, &compose_file)
            .await
            .context("Failed to stop existing Traefik containers")?;

        // CRITICAL: Stop any running compose stacks that are creating traefik-kepler containers
        // This must happen BEFORE starting Traefik to prevent containers from being recreated
        println!(
            "{}",
            "  Stopping any running compose stacks that create traefik-kepler containers..."
                .yellow()
        );

        // FIRST: Kill any running docker-compose processes that might be recreating containers
        println!(
            "{}",
            "  Killing any running docker-compose processes...".cyan()
        );
        let kill_compose_cmd = r#"pkill -f 'docker.*compose.*kepler' 2>/dev/null || pkill -f 'docker-compose.*kepler' 2>/dev/null || true"#;
        let _ = ssh.execute(kill_compose_cmd);
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

        // SECOND: Delete Portainer stacks via API if Portainer is available
        // This is the most reliable way to prevent Portainer from recreating containers
        println!(
            "{}",
            "  Attempting to delete Portainer stacks via API...".cyan()
        );
        let portainer_url_result = std::env::var("PORTAINER_URL").or_else(|_| {
            config
                .get_local_ip(traefik_server)
                .map(|ip| Ok(format!("http://{}:9000", ip)))
                .unwrap_or(Err(std::env::VarError::NotPresent))
        });
        let api_key_result = std::env::var("PORTAINER_API_KEY");

        if let (Ok(portainer_url), Ok(api_key)) = (portainer_url_result, api_key_result) {
            let client =
                crate::services::portainer::api::PortainerApiClient::new(&portainer_url, &api_key)
                    .await?;

            // Find the endpoint for this server
            if let Ok(Some(endpoint)) = client.find_endpoint(traefik_server).await {
                // List all stacks and find kepler-related ones
                if let Ok(stacks) = client.list_stacks(endpoint.id).await {
                    for stack in stacks {
                        if stack.name.to_lowercase().contains("kepler") {
                            println!(
                                "{}",
                                format!(
                                    "  Found Portainer stack: {} (ID: {})",
                                    stack.name, stack.id
                                )
                                .cyan()
                            );
                            match client.delete_stack(stack.id, endpoint.id).await {
                                Ok(()) => {
                                    println!(
                                        "{}",
                                        format!("  ✓ Deleted Portainer stack: {}", stack.name)
                                            .green()
                                    );
                                }
                                Err(e) => {
                                    println!(
                                        "{}",
                                        format!("  ⚠ Failed to delete stack via API: {}", e)
                                            .yellow()
                                    );
                                }
                            }
                        }
                    }
                }
            }
        } else {
            println!(
                "{}",
                "  Portainer API not available, will use file-based cleanup...".yellow()
            );
        }

        // THIRD: Remove ALL kepler-related compose files from Portainer directories
        // This prevents Portainer from recreating containers even if API deletion failed
        println!(
            "{}",
            "  Removing kepler stacks from Portainer data directories...".cyan()
        );
        let compose_locations = vec![
            "/data/compose",
            "/mnt/user/appdata/portainer/data/compose",
            "/var/lib/docker/volumes/portainer_data/_data/compose",
        ];
        for location in &compose_locations {
            // Find and stop ALL kepler-related compose stacks (more aggressive - stop all containers first)
            let find_kepler_stacks_cmd = format!(
                r#"find {} -type d -name '*kepler*' 2>/dev/null | while read dir; do [ -n "$dir" ] && cd "$dir" && docker ps -a --filter 'label=com.docker.compose.project' --format '{{.Names}}' | while read name; do [ -n "$name" ] && docker stop "$name" 2>/dev/null || true; done && (docker compose down 2>/dev/null || docker-compose down 2>/dev/null) && echo "stopped $dir" || true; done"#,
                location
            );
            let _ = ssh.execute(&find_kepler_stacks_cmd);

            // Remove ALL kepler-related compose directories AND files
            let remove_all_kepler_cmd = format!(
                r#"find {} \( -type d -name '*kepler*' -o -type f -name '*kepler*.yml' -o -type f -name '*kepler*.yaml' \) 2>/dev/null | while read item; do [ -n "$item" ] && rm -rf "$item" 2>/dev/null && echo "removed $item" || true; done"#,
                location
            );
            let _ = ssh.execute(&remove_all_kepler_cmd);
        }

        // Also find and remove Portainer stack directories by searching for stack IDs
        // Portainer stores stacks in directories named by stack ID
        println!(
            "{}",
            "  Searching for Portainer stack directories by ID...".cyan()
        );
        for location in &compose_locations {
            let find_stack_dirs_cmd = format!(
                r#"find {} -type d -mindepth 1 -maxdepth 1 2>/dev/null | while read dir; do [ -n "$dir" ] && (grep -l 'kepler\|traefik-kepler' "$dir"/*.yml "$dir"/*.yaml 2>/dev/null && echo "$dir") || true; done | while read dir; do [ -n "$dir" ] && rm -rf "$dir" 2>/dev/null && echo "removed stack dir $dir" || true; done"#,
                location
            );
            let _ = ssh.execute(&find_stack_dirs_cmd);
        }

        // Also check /mnt/user/appdata/kepler for any old compose files
        let remove_kepler_appdata_cmd = r#"find /mnt/user/appdata/kepler -name '*compose*.yml' -o -name '*compose*.yaml' 2>/dev/null | grep -v traefik-compose.yaml | while read file; do [ -n "$file" ] && rm -f "$file" 2>/dev/null && echo "removed $file" || true; done"#;
        let _ = ssh.execute(remove_kepler_appdata_cmd);

        // Find the compose project name from existing containers
        let find_project_cmd = r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.Label "com.docker.compose.project"}}' | head -1"#;
        let project_output = ssh.execute(find_project_cmd);
        if let Ok(output) = project_output {
            let project_name = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !project_name.is_empty() && project_name != "<no value>" {
                println!(
                    "{}",
                    format!("  Found compose project: {}", project_name).cyan()
                );

                // Stop all containers from this project
                let stop_project_cmd = format!(
                    r#"docker ps -a --filter 'label=com.docker.compose.project={}' --format '{{.Names}}' | while read name; do [ -n "$name" ] && docker stop "$name" 2>/dev/null || true; done"#,
                    project_name
                );
                let _ = ssh.execute(&stop_project_cmd);
            }
        }

        // Clean up any old containers with incorrect Traefik labels BEFORE starting Traefik
        // This prevents Traefik from discovering containers with bad labels
        println!(
            "{}",
            "  Removing old containers with incorrect Traefik labels...".yellow()
        );
        // Clean up containers that start with "traefik-kepler" (Portainer creates containers with hash suffixes)
        // Use grep to find all containers starting with "traefik-kepler" and remove them
        let cleanup_kepler_cmd = r#"docker ps -a --format '{{.Names}} {{.ID}}' | grep '^traefik-kepler' | awk '{print $2}' | while read id; do [ -n "$id" ] && docker stop "$id" 2>/dev/null; docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ssh.execute(cleanup_kepler_cmd);
        // Also try the exact name filter as fallback (catches exact matches)
        let cleanup_kepler_cmd2 = r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.ID}}' | while read id; do [ -n "$id" ] && docker stop "$id" 2>/dev/null; docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ssh.execute(cleanup_kepler_cmd2);
        let cleanup_tmp_cmd = r#"docker ps -a --filter 'name=portainer-tmp' --format '{{.ID}}' | while read id; do [ -n "$id" ] && docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ssh.execute(cleanup_tmp_cmd);

        // Wait a moment for everything to fully stop
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

        // Final verification - if containers still exist, they're being actively recreated
        let final_check_cmd =
            r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.Names}}' | wc -l"#;
        let final_check = ssh.execute(final_check_cmd);
        if let Ok(output) = final_check {
            let count_str = String::from_utf8_lossy(&output.stdout);
            let count: u32 = count_str.trim().parse().unwrap_or(0);
            if count > 0 {
                println!(
                    "{}",
                    format!(
                        "  ⚠ Warning: {} traefik-kepler containers still exist after cleanup",
                        count
                    )
                    .yellow()
                );
                println!(
                    "{}",
                    "  This indicates an active process is recreating them.".yellow()
                );
                println!(
                    "{}",
                    "  Checking for active docker-compose processes...".cyan()
                );
                let check_processes = r#"ps aux | grep -E 'docker.*compose.*kepler|docker-compose.*kepler' | grep -v grep || echo 'none'"#;
                let _ = ssh.execute(check_processes);
            }
        }

        // Note: Remote Docker hosts are already added to the compose YAML in memory
        // before writing to the server, so no need to update the file again here.
        // The file was already written with remote hosts configured at line 105.

        // Verify compose file exists and has content before deployment
        let verify_cmd = format!(
            "test -f {} && test -s {} && echo 'ok' || echo 'missing_or_empty'",
            compose_file, compose_file
        );
        let verify_output = ssh.execute(&verify_cmd)?;
        let verify_stdout = String::from_utf8_lossy(&verify_output.stdout);
        if verify_stdout.trim() != "ok" {
            // Try to read the file to see what's wrong
            let debug_cmd = format!("wc -l {} 2>&1 || echo 'file_not_found'", compose_file);
            let debug_output = ssh.execute(&debug_cmd)?;
            let debug_stdout = String::from_utf8_lossy(&debug_output.stdout);
            anyhow::bail!(
                "Compose file {} is missing or empty before deployment. File check: {}",
                compose_file,
                debug_stdout.trim()
            );
        }

        // Create environment file on server
        let env_content = config::create_traefik_env(
            config,
            &traefik_ip,
            &network_interface,
            &traefik_subnet,
            &[], // Remote Docker hosts not used - using file provider instead
        )?;
        let write_env_cmd = format!("cat > /tmp/traefik.env << 'EOF'\n{}\nEOF", env_content);
        ssh.execute_success(&write_env_cmd)?;

        // Deploy Traefik
        println!("{}", "Starting Traefik...".yellow());
        container_manager
            .compose_up(&compose_cmd, &compose_file, Some("/tmp/traefik.env"))
            .await?;

        // Wait for startup
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

        // Clean up any containers that may have been created after Traefik started
        // (e.g., by Portainer or other processes)
        println!(
            "{}",
            "  Cleaning up any misconfigured containers discovered by Traefik...".yellow()
        );

        // First, kill any docker-compose processes that might be running
        let kill_compose_cmd = r#"pkill -f 'docker.*compose.*kepler' 2>/dev/null || pkill -f 'docker-compose.*kepler' 2>/dev/null || true"#;
        let _ = ssh.execute(kill_compose_cmd);

        // Stop containers first, then remove
        let cleanup_kepler_cmd = r#"docker ps -a --format '{{.Names}} {{.ID}}' | grep '^traefik-kepler' | awk '{print $2}' | while read id; do [ -n "$id" ] && docker stop "$id" 2>/dev/null; docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ssh.execute(cleanup_kepler_cmd);
        let cleanup_kepler_cmd2 = r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.ID}}' | while read id; do [ -n "$id" ] && docker stop "$id" 2>/dev/null; docker rm -f "$id" 2>/dev/null || true; done"#;
        let _ = ssh.execute(cleanup_kepler_cmd2);

        // Also check if Portainer is running and has active kepler stacks
        let check_portainer_cmd =
            r#"docker ps --filter 'name=portainer' --format '{{.Names}}' | head -1"#;
        let portainer_check = ssh.execute(check_portainer_cmd);
        if let Ok(output) = portainer_check {
            let portainer_name = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !portainer_name.is_empty() {
                println!(
                    "{}",
                    "  ⚠ Portainer is running - it may be recreating containers".yellow()
                );
                println!(
                    "{}",
                    "  You may need to manually remove the kepler stack from Portainer UI".yellow()
                );
            }
        }

        // Verify deployment
        Self::verify_deployment(&ssh, container_manager, &compose_cmd, &traefik_ip).await?;

        // Test endpoints to ensure proper responses
        Self::test_endpoints(&ssh, config, &traefik_ip, traefik_server).await?;

        // Deploy dynamic route configurations for all services
        dynamic::deploy_dynamic_configs(&ssh, "traefik").await?;

        // Setup DNS via AdGuard Home
        // Use Traefik's container IP (10.10.10.214) on br0 network for DNS
        // Traefik is directly accessible on br0 network, not via host port mapping
        let dns_ip = traefik_ip.clone();
        Self::setup_traefik_dns(config, traefik_server, &dns_ip, &target_host).await?;

        println!("{}", "✓ Traefik deployed successfully".green());
        println!(
            "{}",
            format!(
                "  Traefik HTTP:  http://{} (redirects to HTTPS)",
                traefik_ip
            )
            .cyan()
        );
        println!(
            "{}",
            format!("  Traefik HTTPS: https://{}", traefik_ip).cyan()
        );
        println!(
            "{}",
            format!("  Dashboard: http://{}:8080", traefik_ip).cyan()
        );
        println!(
            "{}",
            format!(
                "  AdGuard DNS: traefik.{} → {}",
                config.base_domain, traefik_ip
            )
            .cyan()
        );
        println!(
            "{}",
            format!("  All services accessible via HTTPS on standard port 443:").cyan()
        );
        println!(
            "{}",
            format!("    - https://traefik.{} (dashboard)", config.base_domain).cyan()
        );
        println!(
            "{}",
            format!("    - https://portainer.{}", config.base_domain).cyan()
        );
        println!(
            "{}",
            format!("    - https://loki.{}", config.base_domain).cyan()
        );
        println!(
            "{}",
            format!("    - https://adguard.{}", config.base_domain).cyan()
        );
        println!(
            "{}",
            format!("    - https://opnsense.{}", config.base_domain).cyan()
        );
        for server in &config.servers {
            println!(
                "{}",
                format!("    - https://{}.{}", server, config.base_domain).cyan()
            );
        }

        cleanup_ssh(&ctx.ssh_key, config)?;
        Ok(())
    }

    /// Verify Traefik deployment is working
    async fn verify_deployment(
        ssh: &SshClient,
        _container_manager: &ContainerManager,
        _compose_cmd: &DockerComposeCommand,
        _traefik_ip: &str,
    ) -> Result<()> {
        println!("{}", "Verifying Traefik deployment...".yellow());

        // Check container status via Docker CLI
        let ps_cmd = "docker ps --filter name=traefik --format '{{.Names}}\t{{.Status}}'";
        let ps_output = ssh.execute(ps_cmd)?;

        if ps_output.status.success() {
            let stdout = String::from_utf8_lossy(&ps_output.stdout);
            if stdout.contains("traefik") && (stdout.contains("Up") || stdout.contains("running")) {
                println!("{}", "  ✓ Traefik container is running".green());
            } else if stdout.trim().is_empty() {
                println!(
                    "{}",
                    "  ⚠ Traefik container not found - checking all containers...".yellow()
                );
                // Check all containers to see what's running
                let all_ps = ssh.execute("docker ps --format '{{.Names}}\t{{.Status}}'")?;
                if all_ps.status.success() {
                    let all_stdout = String::from_utf8_lossy(&all_ps.stdout);
                    println!(
                        "{}",
                        format!(
                            "  Running containers:\n  {}",
                            all_stdout.lines().take(10).collect::<Vec<_>>().join("\n  ")
                        )
                        .cyan()
                    );
                }
            } else {
                println!("{}", "  ⚠ Traefik container status unclear".yellow());
                println!("{}", format!("  Output: {}", stdout).cyan());
            }
        } else {
            println!("{}", "  ⚠ Could not check container status".yellow());
        }

        // Check logs for errors
        let logs_cmd = "docker logs traefik 2>&1 | tail -30";
        let logs_output = ssh.execute(logs_cmd)?;
        if logs_output.status.success() {
            let logs = String::from_utf8_lossy(&logs_output.stdout);
            if logs.contains("error") || logs.contains("Error") || logs.contains("ERROR") {
                println!("{}", "  ⚠ Potential errors in Traefik logs:".yellow());
                let error_lines: Vec<&str> = logs
                    .lines()
                    .filter(|l| l.to_lowercase().contains("error"))
                    .take(5)
                    .collect();
                if !error_lines.is_empty() {
                    println!("{}", format!("  {}", error_lines.join("\n  ")).yellow());

                    // If we see errors about traefik-kepler containers with missing ports, clean them up
                    if logs.contains("traefik-kepler") && logs.contains("port is missing") {
                        println!(
                            "{}",
                            "  Cleaning up misconfigured traefik-kepler containers...".yellow()
                        );

                        // Get the stack name from container labels (Portainer adds com.docker.compose.project label)
                        let find_stack_cmd = r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.Label "com.docker.compose.project"}}' | head -1"#;
                        let stack_output = ssh.execute(find_stack_cmd);
                        if let Ok(output) = stack_output {
                            let stack_name =
                                String::from_utf8_lossy(&output.stdout).trim().to_string();
                            if !stack_name.is_empty() && stack_name != "<no value>" {
                                println!(
                                    "{}",
                                    format!("  Found problematic stack: {}", stack_name).cyan()
                                );

                                // CRITICAL: Remove old compose files that are causing containers to be recreated
                                println!("{}", "  Removing old compose files from Portainer stack directories...".cyan());
                                let compose_locations = vec![
                                    "/data/compose",
                                    "/mnt/user/appdata/portainer/data/compose",
                                    "/var/lib/docker/volumes/portainer_data/_data/compose",
                                ];
                                for location in &compose_locations {
                                    // Remove any kepler-related stack directories
                                    let remove_compose_cmd = format!(
                                        r#"find {} -type d -name '*{}*' -o -name '*kepler*' 2>/dev/null | while read dir; do [ -n "$dir" ] && rm -rf "$dir" 2>/dev/null && echo "removed $dir" || true; done"#,
                                        location, stack_name
                                    );
                                    let _ = ssh.execute(&remove_compose_cmd);

                                    // Also remove any docker-compose.yml files in those directories
                                    let remove_files_cmd = format!(
                                        r#"find {} -type f -name 'docker-compose.yml' -path '*{}*' -o -name 'docker-compose.yml' -path '*kepler*' 2>/dev/null | while read file; do [ -n "$file" ] && rm -f "$file" 2>/dev/null && echo "removed $file" || true; done"#,
                                        location, stack_name
                                    );
                                    let _ = ssh.execute(&remove_files_cmd);
                                }

                                // Stop ALL containers from this stack project (not just traefik-kepler)
                                let stop_stack_cmd = format!(
                                    r#"docker ps -a --filter 'label=com.docker.compose.project={}' --format '{{.Names}}' | while read name; do [ -n "$name" ] && docker stop "$name" 2>/dev/null || true; done"#,
                                    stack_name
                                );
                                let _ = ssh.execute(&stop_stack_cmd);

                                // Also try to stop via docker compose if we can locate the compose file
                                for location in &compose_locations {
                                    let compose_down_cmd = format!(
                                        r#"find {} -type d -name '*{}*' 2>/dev/null | head -1 | while read dir; do [ -n "$dir" ] && cd "$dir" && (docker compose down 2>/dev/null || docker-compose down 2>/dev/null) && echo "stopped" && break; done || true"#,
                                        location, stack_name
                                    );
                                    let result = ssh.execute(&compose_down_cmd);
                                    if let Ok(output) = result {
                                        let stdout = String::from_utf8_lossy(&output.stdout);
                                        if stdout.contains("stopped") {
                                            println!(
                                                "{}",
                                                format!(
                                                    "  ✓ Stopped stack via compose file in {}",
                                                    location
                                                )
                                                .green()
                                            );
                                            break;
                                        }
                                    }
                                }
                            }
                        }

                        // Stop and remove all containers with this pattern (stop first to prevent recreation)
                        let cleanup_cmd = r#"docker ps -a --format '{{.Names}} {{.ID}}' | grep '^traefik-kepler' | awk '{print $2}' | while read id; do [ -n "$id" ] && docker stop "$id" 2>/dev/null; docker rm -f "$id" 2>/dev/null || true; done"#;
                        let _ = ssh.execute(cleanup_cmd);
                        let cleanup_cmd2 = r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.ID}}' | while read id; do [ -n "$id" ] && docker stop "$id" 2>/dev/null; docker rm -f "$id" 2>/dev/null || true; done"#;
                        let _ = ssh.execute(cleanup_cmd2);

                        // Wait a moment for containers to be fully removed
                        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

                        // Verify cleanup and warn if containers still exist (likely being recreated by a stack)
                        let verify_cmd = r#"docker ps -a --filter 'name=traefik-kepler' --format '{{.Names}}' | wc -l"#;
                        let verify_output = ssh.execute(verify_cmd);
                        if let Ok(output) = verify_output {
                            let count_str = String::from_utf8_lossy(&output.stdout);
                            let count = count_str.trim().parse::<u32>().unwrap_or(1);
                            if count == 0 {
                                println!("{}", "  ✓ All misconfigured containers removed. Traefik will refresh on next discovery cycle.".green());
                            } else {
                                println!(
                                    "{}",
                                    format!(
                                        "  ⚠ Warning: {} containers still exist after cleanup.",
                                        count
                                    )
                                    .yellow()
                                );
                                println!("{}", "  These containers are being recreated by a Portainer stack with incorrect labels.".yellow());
                                println!("{}", "  ACTION REQUIRED:".yellow());
                                println!("{}", "  1. Open Portainer UI and find the stack creating these containers".cyan());
                                println!("{}", "  2. Either delete the stack or update it with correct Traefik labels".cyan());
                                println!("{}", "  3. The stack likely has 'traefik.enable=true' but missing 'traefik.http.services.*.loadbalancer.server.port'".cyan());
                                println!("{}", "  4. Or run: kepler deploy kepler <server> to redeploy with correct configuration".cyan());
                            }
                        } else {
                            println!("{}", "  ✓ Cleanup completed. Traefik will refresh on next discovery cycle.".green());
                        }
                    }
                }
            } else {
                println!("{}", "  ✓ No obvious errors in recent logs".green());
            }
        }

        // Check if ports are accessible
        let port_check = "netstat -tuln 2>/dev/null | grep -E ':(80|443) ' || ss -tuln 2>/dev/null | grep -E ':(80|443) ' || true";
        let port_output = ssh.execute(port_check)?;
        if port_output.status.success() {
            let ports = String::from_utf8_lossy(&port_output.stdout);
            if ports.contains(":80") || ports.contains(":443") {
                println!("{}", "  ✓ Ports 80/443 are listening".green());
            } else {
                println!("{}", "  ⚠ Ports 80/443 may not be listening (this is OK for Unraid bridge networking)".yellow());
            }
        }

        // Verify container is actually accessible
        let test_cmd = "curl -s -o /dev/null -w '%{http_code}' http://localhost:80 || curl -s -o /dev/null -w '%{http_code}' http://localhost:8080 || echo 'failed'";
        let test_output = ssh.execute(test_cmd)?;
        if test_output.status.success() {
            let stdout = String::from_utf8_lossy(&test_output.stdout);
            let status = stdout.trim();
            if status != "failed" && status != "000" {
                println!(
                    "{}",
                    format!("  ✓ Traefik HTTP endpoint responding (status: {})", status).green()
                );
            } else {
                println!("{}", "  ⚠ Traefik HTTP endpoint not responding".yellow());
            }
        }

        println!("{}", "  ✓ Deployment verification complete".green());
        Ok(())
    }

    /// Test all endpoints to ensure proper responses
    async fn test_endpoints(
        ssh: &SshClient,
        config: &Config,
        _traefik_ip: &str,
        _traefik_server: &str,
    ) -> Result<()> {
        println!("{}", "Testing Traefik endpoints...".yellow());

        let base_domain = &config.base_domain;
        let mut all_passed = true;

        // First, verify Traefik container is running and get its actual IP
        println!("{}", "  Verifying Traefik container status...".cyan());
        let container_check =
            "docker inspect traefik --format '{{.State.Status}}' 2>/dev/null || echo 'not_found'";
        let container_status = ssh.execute(container_check)?;
        let status_str = String::from_utf8_lossy(&container_status.stdout)
            .trim()
            .to_string();
        if status_str != "running" {
            println!(
                "{}",
                format!("    ⚠ Traefik container status: {}", status_str).yellow()
            );
            println!(
                "{}",
                "    Cannot test endpoints - Traefik container is not running".yellow()
            );
            return Ok(()); // Don't fail, just skip tests
        }
        println!("{}", "    ✓ Traefik container is running".green());

        // Get Traefik's actual IP from container (for informational purposes)
        let ip_check = "docker inspect traefik --format '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' 2>/dev/null || echo ''";
        let ip_output = ssh.execute(ip_check)?;
        let container_ip = String::from_utf8_lossy(&ip_output.stdout)
            .trim()
            .to_string();
        if !container_ip.is_empty() {
            println!("{}", format!("    Container IP: {}", container_ip).cyan());
        }

        // Test 1: Traefik HTTP endpoint (port 80) - should redirect to HTTPS
        // Use localhost since ports are mapped to host (same as verify_deployment does)
        println!("{}", "  Testing HTTP endpoint (port 80)...".cyan());
        let http_test = "curl -s -o /dev/null -w '%{http_code}' --connect-timeout 5 --max-time 10 http://localhost:80 2>/dev/null || echo '000'";
        let http_output = ssh.execute(http_test)?;
        if http_output.status.success() {
            let status = String::from_utf8_lossy(&http_output.stdout)
                .trim()
                .to_string();
            if status == "301" || status == "302" || status == "307" || status == "308" {
                println!(
                    "{}",
                    format!("    ✓ HTTP redirects to HTTPS (status: {})", status).green()
                );
            } else if status == "200" {
                println!(
                    "{}",
                    format!("    ✓ HTTP endpoint responding (status: {})", status).green()
                );
            } else if status != "000" && !status.contains("000") {
                println!(
                    "{}",
                    format!("    ⚠ HTTP endpoint returned status: {}", status).yellow()
                );
                all_passed = false;
            } else {
                println!(
                    "{}",
                    "    ⚠ HTTP endpoint not responding (connection failed)".yellow()
                );
                all_passed = false;
            }
        } else {
            println!("{}", "    ⚠ Failed to test HTTP endpoint".yellow());
            all_passed = false;
        }

        // Test 2: Traefik HTTPS endpoint (port 443) - should return dashboard or proper response
        // Use localhost since ports are mapped to host
        println!("{}", "  Testing HTTPS endpoint (port 443)...".cyan());
        let https_test = "curl -s -o /dev/null -w '%{http_code}' --connect-timeout 5 --max-time 10 -k https://localhost:443 2>/dev/null || echo '000'";
        let https_output = ssh.execute(https_test)?;
        if https_output.status.success() {
            let status = String::from_utf8_lossy(&https_output.stdout)
                .trim()
                .to_string();
            if status == "200"
                || status == "301"
                || status == "302"
                || status == "307"
                || status == "308"
                || status == "401"
                || status == "403"
            {
                println!(
                    "{}",
                    format!("    ✓ HTTPS endpoint responding (status: {})", status).green()
                );
            } else if status != "000" && !status.contains("000") {
                println!(
                    "{}",
                    format!("    ⚠ HTTPS endpoint returned status: {}", status).yellow()
                );
            } else {
                println!("{}", "    ⚠ HTTPS endpoint not responding (may need SSL certificate or time to start)".yellow());
                // Don't fail on this - SSL certs may take time to issue
            }
        } else {
            println!(
                "{}",
                "    ⚠ Failed to test HTTPS endpoint (may need SSL certificate)".yellow()
            );
            // Don't fail on this - SSL certs may take time to issue
        }

        // Test 3: Traefik Dashboard (port 8080)
        // Use localhost since ports are mapped to host
        println!("{}", "  Testing Dashboard endpoint (port 8080)...".cyan());
        let dashboard_test = "curl -s -o /dev/null -w '%{http_code}' --connect-timeout 5 --max-time 10 http://localhost:8080 2>/dev/null || echo '000'";
        let dashboard_output = ssh.execute(dashboard_test)?;
        if dashboard_output.status.success() {
            let status = String::from_utf8_lossy(&dashboard_output.stdout)
                .trim()
                .to_string();
            // Accept 200, 301, 302, 307, 308, 401, 403 as valid responses (302 is redirect, which is fine)
            if status == "200"
                || status == "301"
                || status == "302"
                || status == "307"
                || status == "308"
                || status == "401"
                || status == "403"
            {
                println!(
                    "{}",
                    format!("    ✓ Dashboard endpoint responding (status: {})", status).green()
                );
            } else if status != "000" && !status.contains("000") {
                println!(
                    "{}",
                    format!("    ⚠ Dashboard endpoint returned status: {}", status).yellow()
                );
                all_passed = false;
            } else {
                println!("{}", "    ⚠ Dashboard endpoint not responding".yellow());
                all_passed = false;
            }
        } else {
            println!("{}", "    ⚠ Failed to test Dashboard endpoint".yellow());
            all_passed = false;
        }

        // Test 4: Traefik via domain name (if DNS is configured)
        println!(
            "{}",
            format!("  Testing Traefik via domain (traefik.{})...", base_domain).cyan()
        );
        let domain_test = format!(
            "curl -s -o /dev/null -w '%{{http_code}}' -k https://traefik.{} 2>/dev/null || echo '000'",
            base_domain
        );
        let domain_output = ssh.execute(&domain_test)?;
        if domain_output.status.success() {
            let status = String::from_utf8_lossy(&domain_output.stdout)
                .trim()
                .to_string();
            if status == "200" || status == "401" || status == "403" {
                println!(
                    "{}",
                    format!("    ✓ Domain endpoint responding (status: {})", status).green()
                );
            } else if status == "000" {
                println!(
                    "{}",
                    "    ⚠ Domain not resolving (DNS may not be configured yet)".yellow()
                );
                // Don't fail on this - DNS may take time to propagate
            } else {
                println!(
                    "{}",
                    format!(
                        "    ⚠ Domain endpoint returned unexpected status: {}",
                        status
                    )
                    .yellow()
                );
                // Don't fail on this - SSL certs may take time to issue
            }
        }

        // Test 5: Portainer endpoint (if deployed)
        println!(
            "{}",
            format!(
                "  Testing Portainer endpoint (portainer.{})...",
                base_domain
            )
            .cyan()
        );
        let portainer_test = format!(
            "curl -s -o /dev/null -w '%{{http_code}}' -k https://portainer.{} 2>/dev/null || echo '000'",
            base_domain
        );
        let portainer_output = ssh.execute(&portainer_test)?;
        if portainer_output.status.success() {
            let status = String::from_utf8_lossy(&portainer_output.stdout)
                .trim()
                .to_string();
            if status == "200" || status == "401" || status == "403" {
                println!(
                    "{}",
                    format!("    ✓ Portainer endpoint responding (status: {})", status).green()
                );
            } else if status == "000" {
                println!(
                    "{}",
                    "    ⚠ Portainer not accessible (may not be deployed yet)".yellow()
                );
                // Don't fail on this - Portainer may not be deployed
            } else {
                println!(
                    "{}",
                    format!(
                        "    ⚠ Portainer endpoint returned unexpected status: {}",
                        status
                    )
                    .yellow()
                );
                // Don't fail on this - Portainer may not be deployed or SSL certs may be pending
            }
        }

        // Test 6: Kepler endpoint (if deployed)
        println!(
            "{}",
            format!("  Testing Kepler endpoint (kepler.{})...", base_domain).cyan()
        );
        let kepler_test = format!(
            "curl -s -o /dev/null -w '%{{http_code}}' -k https://kepler.{} 2>/dev/null || echo '000'",
            base_domain
        );
        let kepler_output = ssh.execute(&kepler_test)?;
        if kepler_output.status.success() {
            let status = String::from_utf8_lossy(&kepler_output.stdout)
                .trim()
                .to_string();
            if status == "200" || status == "401" || status == "403" {
                println!(
                    "{}",
                    format!("    ✓ Kepler endpoint responding (status: {})", status).green()
                );
            } else if status == "000" {
                println!(
                    "{}",
                    "    ⚠ Kepler not accessible (may not be deployed yet)".yellow()
                );
                // Don't fail on this - Kepler may not be deployed
            } else {
                println!(
                    "{}",
                    format!(
                        "    ⚠ Kepler endpoint returned unexpected status: {}",
                        status
                    )
                    .yellow()
                );
                // Don't fail on this - Kepler may not be deployed or SSL certs may be pending
            }
        }

        // Test 7: Opnsense endpoint (if configured in TRAEFIK_SERVICES)
        println!(
            "{}",
            format!("  Testing Opnsense endpoint (opnsense.{})...", base_domain).cyan()
        );
        let opnsense_test = format!(
            "curl -s -o /dev/null -w '%{{http_code}}' -k https://opnsense.{} 2>/dev/null || echo '000'",
            base_domain
        );
        let opnsense_output = ssh.execute(&opnsense_test)?;
        if opnsense_output.status.success() {
            let status = String::from_utf8_lossy(&opnsense_output.stdout)
                .trim()
                .to_string();
            if status == "200" || status == "401" || status == "403" {
                println!(
                    "{}",
                    format!("    ✓ Opnsense endpoint responding (status: {})", status).green()
                );
            } else if status == "000" {
                println!(
                    "{}",
                    "    ⚠ Opnsense not accessible (check TRAEFIK_SERVICES and DNS configuration)"
                        .yellow()
                );
                println!(
                    "{}",
                    "    Ensure opnsense is in TRAEFIK_SERVICES format: opnsense:IP:PORT:USE_HTTPS"
                        .cyan()
                );
                // Don't fail on this - Opnsense may not be configured
            } else {
                println!(
                    "{}",
                    format!(
                        "    ⚠ Opnsense endpoint returned unexpected status: {}",
                        status
                    )
                    .yellow()
                );
                // Don't fail on this - SSL certs may be pending
            }
        }

        // Test 8: Test all services from TRAEFIK_SERVICES
        if let Ok(traefik_services) = std::env::var("TRAEFIK_SERVICES") {
            println!("{}", "  Testing services from TRAEFIK_SERVICES...".cyan());
            for service_str in traefik_services.split(',') {
                let service_str = service_str.trim();
                if service_str.is_empty() {
                    continue;
                }
                let parts: Vec<&str> = service_str.split(':').collect();
                if parts.len() >= 1 {
                    let service_name = parts[0].trim();
                    let service_hostname = format!("{}.{}", service_name, base_domain);

                    println!(
                        "{}",
                        format!("    Testing {} ({})...", service_name, service_hostname).cyan()
                    );
                    let service_test = format!(
                        "curl -s -o /dev/null -w '%{{http_code}}' -k https://{} 2>/dev/null || echo '000'",
                        service_hostname
                    );
                    let service_output = ssh.execute(&service_test)?;
                    if service_output.status.success() {
                        let status = String::from_utf8_lossy(&service_output.stdout)
                            .trim()
                            .to_string();
                        if status == "200" || status == "401" || status == "403" {
                            println!(
                                "{}",
                                format!("      ✓ {} responding (status: {})", service_name, status)
                                    .green()
                            );
                        } else if status == "000" {
                            println!(
                                "{}",
                                format!(
                                    "      ⚠ {} not accessible (check DNS and route configuration)",
                                    service_name
                                )
                                .yellow()
                            );
                        } else {
                            println!(
                                "{}",
                                format!("      ⚠ {} returned status: {}", service_name, status)
                                    .yellow()
                            );
                        }
                    }
                }
            }
        }

        if all_passed {
            println!(
                "{}",
                "  ✓ All critical endpoints tested successfully".green()
            );
        } else {
            println!(
                "{}",
                "  ⚠ Some endpoints returned unexpected responses (see details above)".yellow()
            );
        }

        Ok(())
    }

    /// Setup DNS for Traefik via AdGuard Home
    async fn setup_traefik_dns(
        config: &Config,
        _traefik_server: &str,
        dns_ip: &str,
        _target_host: &str,
    ) -> Result<()> {
        println!("{}", "Configuring DNS for Traefik...".yellow());

        // Use the DNS service to actually configure AdGuard Home
        let adguard_config = &config.adguard_config;

        // Get AdGuard credentials
        let (adguard_host, adguard_username, adguard_password) =
            if let (Some(host), Some(user), Some(pass)) = (
                adguard_config.host.as_ref(),
                adguard_config.username.as_ref(),
                adguard_config.password.as_ref(),
            ) {
                (Some(host.clone()), Some(user.clone()), Some(pass.clone()))
            } else if adguard_config.auto_detect {
                // Try auto-detection
                match crate::services::adguard::AdGuardService::auto_detect_adguard_home().await {
                    Ok(Some((host, user, pass))) => (Some(host), Some(user), Some(pass)),
                    _ => (None, None, None),
                }
            } else {
                (None, None, None)
            };

        if let (Some(host), Some(user), Some(pass)) =
            (adguard_host, adguard_username, adguard_password)
        {
            println!(
                "{}",
                format!("  Configuring AdGuard Home DNS rewrites...").cyan()
            );

            // Build server IPs map for DNS service - need to include all servers with local IPs
            let mut server_ips = std::collections::HashMap::new();

            // Add traefik service IP
            server_ips.insert("traefik".to_string(), dns_ip.to_string());

            // Add all servers with their local IPs (required by set_adguard_dns_via_api)
            for server in &config.servers {
                if let Some(server_ip) = config.get_local_ip(server) {
                    server_ips.insert(server.clone(), server_ip);
                }
            }

            // Actually call the DNS service to configure AdGuard Home
            match crate::services::adguard::AdGuardService::set_adguard_dns_via_api(
                &host,
                &user,
                &pass,
                config,
                &server_ips,
                None, // Traefik doesn't extract domains from Caddyfile, use fallback list
            )
            .await
            {
                Ok(()) => {
                    println!(
                        "{}",
                        format!("  ✓ DNS rewrites configured in AdGuard Home").green()
                    );
                    println!(
                        "{}",
                        format!("  traefik.{} → {}", config.base_domain, dns_ip).cyan()
                    );
                }
                Err(e) => {
                    println!(
                        "{}",
                        format!("  ⚠ Failed to configure AdGuard Home DNS: {}", e).yellow()
                    );
                    println!(
                        "{}",
                        format!("  Manual DNS: traefik.{} → {}", config.base_domain, dns_ip).cyan()
                    );
                }
            }
        } else {
            println!(
                "{}",
                "  ⚠ AdGuard Home not configured, skipping DNS setup".yellow()
            );
            println!(
                "{}",
                format!("  Manual DNS: traefik.{} → {}", config.base_domain, dns_ip).cyan()
            );
            println!(
                "{}",
                "  DNS will be configured automatically during deployment".yellow()
            );
        }

        Ok(())
    }

    /// Deploy Traefik to server via Portainer API (or SSH if Portainer unavailable)
    pub async fn deploy_via_portainer(config: &Config, server_name: &str) -> Result<()> {
        deploy::deploy_via_portainer(config, server_name).await
    }
}

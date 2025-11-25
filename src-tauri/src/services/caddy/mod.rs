// Caddy service module
pub mod compose;
pub mod config;
pub mod network;
pub mod vm_deploy;

// Re-export vm_deploy functions for use by provision_vm service
pub use vm_deploy::*;

use crate::config::Config;
use crate::services::tailscale::TailscaleService;
use crate::utils::SshClient;
use crate::utils::{cleanup_ssh, prepare_server_deployment};
use anyhow::{Context, Result};
use colored::*;
use regex::Regex;

/// Service for deploying and managing Caddy
pub struct CaddyService;

impl CaddyService {
    /// Deploy a new Debian VM for Caddy deployment
    pub async fn deploy_vm(
        config: &Config,
        host: &str,
        username: &str,
        password: &str,
    ) -> Result<()> {
        crate::services::provision_vm::provision_vm(config, host, username, password).await
    }

    /// Deploy Caddy to the configured server
    pub async fn deploy(config: &Config) -> Result<()> {
        Self::deploy_with_options(config, false).await
    }

    /// Deploy Caddy to the configured server with options
    pub async fn deploy_with_options(config: &Config, skip_provision: bool) -> Result<()> {
        let caddy_server = config.caddy_server.as_ref().context(
            "CADDY_SERVER environment variable is not set.\n\
                To fix this:\n\
                - Set CADDY_SERVER in Cargo.toml [package.metadata.kepler.caddy] or as an environment variable\n\
                - CI/CD: Add CADDY_SERVER as a repository variable in GitHub\n\
                - CADDY_SERVER must be one of the servers in your DOCKER_HOSTS list\n\
                Example: CADDY_SERVER=maple",
        )?;

        if !config.server_exists(caddy_server) {
            anyhow::bail!(
                "CADDY_SERVER ({}) is not in DOCKER_HOSTS list. Available: {:?}",
                caddy_server,
                config.servers
            );
        }

        // Check if provisioning is needed (password provided), but skip if already provisioning
        if !skip_provision {
            if let Ok(password) = std::env::var("CADDY_PROVISION_PASSWORD") {
                let host = config
                    .get_local_ip(caddy_server)
                    .or_else(|| Some(config.get_fqdn(caddy_server)))
                    .context("Cannot determine host for provisioning")?;
                let username = std::env::var("CADDY_PROVISION_USER")
                    .unwrap_or_else(|_| config.ssh_user.clone());

                println!("{}", "Deployment detected - setting up VM...".yellow());
                Self::deploy_vm(config, &host, &username, &password).await?;
                println!(
                    "{}",
                    "VM deployment complete, continuing with Caddy deployment...".green()
                );
                println!();
            }
        }

        Self::deploy_caddy_internal(config, caddy_server).await
    }

    /// Internal Caddy deployment function (no provisioning check)
    /// This is used when provisioning is already in progress to avoid recursion
    pub async fn deploy_caddy_internal(config: &Config, caddy_server: &str) -> Result<()> {
        // Prepare deployment context (SSH, Container Manager, etc.)
        let ctx = prepare_server_deployment(config, caddy_server).await?;
        let target_host = ctx.target_host.clone();
        let ssh = ctx.ssh.clone();
        let container_manager = &ctx.container_manager;
        let compose_cmd = ctx.compose_cmd.clone();

        // Check if this is an Unraid server (affects network configuration)
        let is_unraid =
            config.is_unraid(caddy_server) || network::check_is_unraid(&ssh).await.unwrap_or(false);

        let caddy_ip = config::get_caddy_ip(config, caddy_server)?;
        let network_interface =
            std::env::var("CADDY_INTERFACE").unwrap_or_else(|_| "eth0".to_string());
        let caddy_subnet = config::get_caddy_subnet(&caddy_ip);
        let server_ip = config
            .get_local_ip(caddy_server)
            .unwrap_or_else(|| target_host.clone());

        // Setup network
        network::setup_network(
            config,
            caddy_server,
            is_unraid,
            &ssh,
            container_manager,
            &caddy_ip,
            &network_interface,
            &caddy_subnet,
            &server_ip,
        )
        .await?;

        // Read and parse compose file locally
        let compose_file = config
            .project_root
            .join("compose-files")
            .join("caddy-compose.yaml");
        if !compose_file.exists() {
            anyhow::bail!("Compose file not found: {:?}", compose_file);
        }

        // Check if Dockerfile exists for building Caddy with Cloudflare plugin
        let dockerfile_dir = config.project_root.join("compose-files").join("caddy");
        let dockerfile_path = dockerfile_dir.join("Dockerfile");
        let use_custom_build = dockerfile_path.exists();

        let compose_content = std::fs::read_to_string(&compose_file)?;
        let mut compose: serde_yaml::Value = serde_yaml::from_str(&compose_content)
            .context("Failed to parse docker-compose.yaml")?;

        // If Dockerfile doesn't exist, use standard image (HTTP-01 challenge only)
        if !use_custom_build {
            println!(
                "{}",
                "  ⚠ Dockerfile not found - using standard Caddy image (HTTP-01 challenge only)"
                    .yellow()
            );
            println!(
                "{}",
                "  For Cloudflare DNS challenge, ensure compose-files/caddy/Dockerfile exists"
                    .yellow()
            );
            // Remove build section and use standard image
            if let Some(services) = compose.get_mut("services").and_then(|s| s.as_mapping_mut()) {
                if let Some(caddy_service) =
                    services.get_mut("caddy").and_then(|s| s.as_mapping_mut())
                {
                    caddy_service.remove("build");
                    caddy_service.insert(
                        serde_yaml::Value::String("image".to_string()),
                        serde_yaml::Value::String("caddy:2-alpine".to_string()),
                    );
                }
            }
        }

        // Prepare compose YAML (modify based on server type)
        if is_unraid {
            crate::utils::docker::prepare_unraid_compose_yaml(
                &mut compose,
                &caddy_ip,
                Some(&["caddy_network"]),
                Some("caddy_bridge"),
            )?;
        } else {
            // For Debian VMs, use /opt/caddy as data directory
            let caddy_data_dir = "/opt/caddy";
            compose::prepare_debian_compose_yaml(&mut compose, caddy_data_dir)?;
        }

        // Use configured compose directory path
        let compose_dir = &config.compose_dir;
        let compose_file = format!("{}/caddy-compose.yaml", compose_dir);

        // Ensure the compose directory exists
        println!(
            "{}",
            format!("  Ensuring compose directory exists: {}", compose_dir).cyan()
        );

        let check_cmd = format!("test -d {} && echo exists || echo missing", compose_dir);
        let check_output = ssh.execute(&check_cmd)?;
        let check_stdout = String::from_utf8_lossy(&check_output.stdout);
        let check_result = check_stdout.trim();

        if check_result == "exists" {
            println!("{}", "  ✓ Directory already exists".green());
        } else {
            // Try with sudo first (needed for /opt directories)
            let sudo_mkdir_cmd = format!("sudo mkdir -p {}", compose_dir);
            let sudo_output = ssh.execute(&sudo_mkdir_cmd)?;

            if sudo_output.status.success() {
                // Set ownership to current user
                let chown_cmd = format!("sudo chown $USER:$USER {}", compose_dir);
                ssh.execute_success(&chown_cmd)?;
                println!("{}", "  ✓ Directory created with sudo".green());
            } else {
                // Fallback: try without sudo (might work if user has permissions)
                let mkdir_cmd = format!("mkdir -p {}", compose_dir);
                let mkdir_output = ssh.execute(&mkdir_cmd)?;
                if !mkdir_output.status.success() {
                    let stderr = String::from_utf8_lossy(&mkdir_output.stderr);
                    anyhow::bail!(
                        "Failed to create compose directory: {}\n  Error: {}\n  Tried both sudo and non-sudo methods.",
                        compose_dir,
                        stderr.trim()
                    );
                }
                println!("{}", "  ✓ Directory created".green());
            }
        }

        // Copy Dockerfile directory if it exists
        if use_custom_build {
            println!(
                "{}",
                "  Copying Dockerfile to server for custom build...".cyan()
            );
            let server_dockerfile_dir = format!("{}/caddy", compose_dir);

            // Ensure the caddy directory exists
            let mkdir_dockerfile = format!("install -d {}", server_dockerfile_dir);
            ssh.execute_success(&mkdir_dockerfile)
                .context("Failed to create caddy directory on server")?;

            // Copy Dockerfile
            let server_dockerfile = format!("{}/Dockerfile", server_dockerfile_dir);
            ssh.copy_file(&dockerfile_path, &server_dockerfile)
                .context("Failed to copy Dockerfile to server")?;

            // Verify Dockerfile was copied
            let verify_dockerfile = format!(
                "test -f {} && echo 'exists' || echo 'missing'",
                server_dockerfile
            );
            let verify_output = ssh.execute(&verify_dockerfile)?;
            let verify_stdout = String::from_utf8_lossy(&verify_output.stdout);
            if verify_stdout.trim() != "exists" {
                anyhow::bail!(
                    "Dockerfile was not copied successfully to {}",
                    server_dockerfile
                );
            }

            println!("{}", "  ✓ Dockerfile copied and verified".green());
        }

        // Verify Cloudflare API token and zone access before deployment
        if let Some(cf_token) =
            crate::services::cloudflare::CloudflareService::get_cloudflare_token()
        {
            println!(
                "{}",
                "  Verifying Cloudflare API token and zone access...".cyan()
            );
            match crate::services::cloudflare::CloudflareService::get_zone_id(
                &config.base_domain,
                &cf_token,
            )
            .await
            {
                Ok(zone_id) => {
                    println!(
                        "{}",
                        format!(
                            "  ✓ Cloudflare zone '{}' accessible (ID: {})",
                            config.base_domain, zone_id
                        )
                        .green()
                    );
                }
                Err(e) => {
                    println!(
                        "{}",
                        format!(
                            "  ⚠ Cloudflare zone verification failed: {}\n  This may cause DNS-01 challenge failures. Ensure:\n  - The zone '{}' exists in your Cloudflare account\n  - The API token has 'Zone → DNS → Edit' permissions for this zone",
                            e, config.base_domain
                        )
                        .yellow()
                    );
                }
            }
        }

        // Write the compose file to server
        println!("{}", "  Writing compose file to server...".cyan());

        let temp_compose = std::env::temp_dir().join("caddy-compose-temp.yaml");
        let mut compose_yaml = serde_yaml::to_string(&compose)?;

        // Verify ports are in the compose file for Debian VMs
        if !is_unraid {
            if !compose_yaml.contains("80:80") || !compose_yaml.contains("443:443") {
                println!(
                    "{}",
                    "  ⚠ Warning: Port mappings not found in compose file!".yellow()
                );
                println!("{}", "  Adding ports manually...".yellow());
                // Manually ensure ports are added
                use serde_yaml::Value;
                if let Some(services) = compose.get_mut("services").and_then(|s| s.as_mapping_mut())
                {
                    if let Some(caddy_service) =
                        services.get_mut("caddy").and_then(|s| s.as_mapping_mut())
                    {
                        let ports = caddy_service
                            .entry(Value::String("ports".to_string()))
                            .or_insert_with(|| Value::Sequence(serde_yaml::Sequence::new()))
                            .as_sequence_mut();
                        if let Some(ports_seq) = ports {
                            ports_seq.clear();
                            ports_seq.push(Value::String("80:80".to_string()));
                            ports_seq.push(Value::String("443:443".to_string()));
                            println!("{}", "  ✓ Ports added manually: 80:80, 443:443".green());
                        }
                    }
                }
                // Re-serialize after manual fix
                compose_yaml = serde_yaml::to_string(&compose)?;
            } else {
                println!(
                    "{}",
                    "  ✓ Port mappings verified in compose file (80:80, 443:443)".green()
                );
            }
        }

        std::fs::write(&temp_compose, &compose_yaml)
            .context("Failed to write compose file to temp location")?;

        match ssh.copy_file(&temp_compose, &compose_file) {
            Ok(()) => {
                println!("{}", "  ✓ SCP reported success".green());
            }
            Err(_) => {
                eprintln!("{}", "  ⚠ SCP failed, trying SSH method...".yellow());
                let write_cmd = format!(
                    "cat > {} << 'KEPLER_EOF'\n{}\nKEPLER_EOF",
                    compose_file, compose_yaml
                );
                ssh.execute_success(&write_cmd)
                    .context("Failed to write compose file via SSH")?;
                println!("{}", "  ✓ File written via SSH".green());
            }
        }
        let _ = std::fs::remove_file(&temp_compose);

        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        // Verify compose file exists
        let verify_cmd = format!(
            "test -f {} && test -s {} && echo 'ok' || echo 'missing_or_empty'",
            compose_file, compose_file
        );
        let verify_output = ssh.execute(&verify_cmd)?;
        let verify_stdout = String::from_utf8_lossy(&verify_output.stdout);
        if verify_stdout.trim() != "ok" {
            anyhow::bail!(
                "Compose file {} is missing or empty before deployment",
                compose_file
            );
        }

        // Discover UI paths on servers BEFORE copying Caddyfile
        println!(
            "{}",
            "Discovering server UI paths before deployment...".yellow()
        );
        let mut discovered_backends = Self::discover_server_ui_paths(&ssh, config).await?;

        // Add Portainer from config if it's on the Caddy server
        if let Some(portainer_host) = &config.portainer_host {
            if portainer_host == caddy_server {
                println!("{}", "  Adding Portainer from config...".cyan());
                // Use host.docker.internal for Debian VMs, server IP for Unraid
                let portainer_backend = if is_unraid {
                    format!("http://{}:9000", server_ip)
                } else {
                    "http://host.docker.internal:9000".to_string()
                };
                discovered_backends.insert("portainer".to_string(), portainer_backend);
                println!("{}", "  ✓ Portainer configured (from kepler.yaml)".green());
            }
        }

        // Add Kepler if it's running on the Caddy server (check for port 14000)
        // Kepler typically runs on the same server as Caddy
        println!(
            "{}",
            "  Checking for Kepler service on Caddy server...".cyan()
        );
        let kepler_port_check = if is_unraid {
            format!("timeout 2 bash -c 'cat < /dev/null > /dev/tcp/{}/14000' 2>/dev/null && echo 'open' || echo 'closed'", server_ip)
        } else {
            "timeout 2 bash -c 'cat < /dev/null > /dev/tcp/host.docker.internal/14000' 2>/dev/null && echo 'open' || echo 'closed'".to_string()
        };
        let kepler_check = ssh.execute(&kepler_port_check)?;
        let kepler_status = String::from_utf8_lossy(&kepler_check.stdout)
            .trim()
            .to_string();
        if kepler_status == "open" {
            let kepler_backend = if is_unraid {
                format!("http://{}:14000", server_ip)
            } else {
                "http://host.docker.internal:14000".to_string()
            };
            discovered_backends.insert("kepler".to_string(), kepler_backend);
            println!("{}", "  ✓ Kepler service found on Caddy server".green());
        } else {
            println!(
                "{}",
                "  ⚠ Kepler service not found on Caddy server (port 14000)".yellow()
            );
        }

        if !discovered_backends.is_empty() {
            println!(
                "{}",
                format!("  Discovered {} backend(s):", discovered_backends.len()).cyan()
            );
            for (server, backend) in &discovered_backends {
                println!("{}", format!("    {} → {}", server, backend).cyan());
            }
        } else {
            println!(
                "{}",
                "  ⚠ No backends discovered, using Caddyfile defaults".yellow()
            );
        }

        // Copy Caddyfile template and update with discovered backends
        println!("{}", "  Copying Caddyfile...".cyan());
        let caddyfile_template = config
            .project_root
            .join("compose-files")
            .join("caddy")
            .join("Caddyfile");

        if !caddyfile_template.exists() {
            anyhow::bail!("Caddyfile not found: {:?}", caddyfile_template);
        }

        let mut caddyfile_content =
            std::fs::read_to_string(&caddyfile_template).context("Failed to read Caddyfile")?;

        // Replace any domain patterns in the Caddyfile with the current base_domain from config
        // This handles cases where the template has old domain names
        // First, do a general replacement for any subdomain.{old_domain} pattern
        // Match any subdomain followed by a domain that's not the current base_domain
        let base_domain = config.base_domain.clone();

        // Pattern to match: subdomain.olddomain.tld where olddomain.tld != base_domain
        // This will match things like "portainer.scottkey.me" and replace with "portainer.scottkey.dev"
        let general_pattern =
            format!(r"([a-zA-Z0-9-]+\.)([a-zA-Z0-9.-]+\.(?:me|dev|com|net|org|io))\b");

        if let Ok(re) = Regex::new(&general_pattern) {
            caddyfile_content = re
                .replace_all(&caddyfile_content, |caps: &regex::Captures| {
                    let subdomain = &caps[1]; // e.g., "portainer."
                    let old_domain = &caps[2]; // e.g., "example.com"

                    // Only replace if the old domain doesn't match the new base domain
                    if old_domain != &base_domain {
                        format!("{}{}", subdomain, base_domain)
                    } else {
                        // Keep it as-is if it already matches
                        caps[0].to_string()
                    }
                })
                .to_string();
        }

        // Also replace email addresses (e.g., "admin@scottkey.me" -> "admin@scottkey.dev")
        // Match any email pattern that doesn't already use the current base_domain
        let email_pattern = r"@([a-zA-Z0-9.-]+\.(?:me|dev|com|net|org|io))\b";
        let email_replacement = format!("@{}", config.base_domain);
        if let Ok(re) = Regex::new(email_pattern) {
            caddyfile_content = re
                .replace_all(&caddyfile_content, email_replacement.as_str())
                .to_string();
        }

        // Update Caddyfile with discovered backend addresses
        if !discovered_backends.is_empty() {
            println!(
                "{}",
                "  Updating Caddyfile with discovered backend addresses...".cyan()
            );
            let original_content = caddyfile_content.clone();
            caddyfile_content =
                Self::update_caddyfile_backends(&caddyfile_content, &discovered_backends, config)?;

            // Add any missing services from discovered_backends that aren't in the Caddyfile
            for (service_name, backend_url) in &discovered_backends {
                let service_domain = format!("{}.{}", service_name, config.base_domain);
                if !caddyfile_content.contains(&service_domain) {
                    println!(
                        "{}",
                        format!(
                            "  Adding missing service: {} → {}",
                            service_domain, backend_url
                        )
                        .cyan()
                    );
                    // Add the service block at the end of the file
                    let service_block = format!(
                        "\n# {}\n{} {{\n    tls {{\n        dns cloudflare {{env.CF_DNS_API_TOKEN}}\n    }}\n    reverse_proxy {}\n}}\n",
                        service_name, service_domain, backend_url
                    );
                    caddyfile_content.push_str(&service_block);
                }
            }

            // Verify something was actually updated
            if caddyfile_content == original_content {
                println!(
                    "{}",
                    "  ⚠ Warning: Caddyfile was not modified - discovered backends may not match server names".yellow()
                );
            }
        } else {
            // Fallback: Update Unraid servers to use HTTP on port 80 (default for Unraid web UI)
            // Also add Portainer from config if not already discovered
            println!(
                "{}",
                "  No backends discovered, applying defaults...".yellow()
            );
            let mut fallback_backends = std::collections::HashMap::new();

            // Add Portainer from config if it's on the Caddy server
            if let Some(portainer_host) = &config.portainer_host {
                if portainer_host == caddy_server {
                    let portainer_backend = if is_unraid {
                        format!("http://{}:9000", server_ip)
                    } else {
                        "http://host.docker.internal:9000".to_string()
                    };
                    fallback_backends.insert("portainer".to_string(), portainer_backend.clone());
                    println!(
                        "{}",
                        format!(
                            "  Adding Portainer from config: portainer → {}",
                            portainer_backend
                        )
                        .cyan()
                    );
                }
            }

            // Check all servers in config - if they're Unraid servers and appear in Caddyfile, add fallback
            for server_name in &config.servers {
                if let Some(server_config) = config.get_server_config(server_name) {
                    // Only apply fallback for Unraid servers
                    if matches!(server_config.server_type, crate::config::ServerType::Unraid) {
                        if let Some(local_ip) = &server_config.local_ip {
                            let server_domain = format!("{}.{}", server_name, config.base_domain);
                            if caddyfile_content.contains(&server_domain) {
                                let backend_url = format!("http://{}:80", local_ip);
                                fallback_backends.insert(server_name.clone(), backend_url.clone());
                                println!(
                                    "{}",
                                    format!(
                                        "  Will apply fallback: {} → {}",
                                        server_name, backend_url
                                    )
                                    .cyan()
                                );
                            }
                        }
                    }
                }
            }

            if !fallback_backends.is_empty() {
                println!(
                    "{}",
                    format!(
                        "  Applying fallback backends for {} server(s)",
                        fallback_backends.len()
                    )
                    .cyan()
                );
                let before_update = caddyfile_content.clone();
                caddyfile_content = Self::update_caddyfile_backends(
                    &caddyfile_content,
                    &fallback_backends,
                    config,
                )?;

                // Verify the update actually changed something
                if caddyfile_content == before_update {
                    println!(
                        "{}",
                        "  ⚠ Warning: Fallback update did not modify Caddyfile - checking update logic".yellow()
                    );
                    // Force update by directly replacing the URLs
                    for (server, backend) in &fallback_backends {
                        let new_line = format!("    reverse_proxy {}", backend);
                        // Try a more aggressive replacement
                        let server_domain = format!("{}.{}", server, config.base_domain);
                        if caddyfile_content.contains(&server_domain) {
                            // Find and replace the reverse_proxy line for this server
                            let lines: Vec<&str> = caddyfile_content.lines().collect();
                            let mut new_lines = Vec::new();
                            let mut in_target_block = false;

                            for line in lines {
                                let trimmed = line.trim();
                                if trimmed.starts_with(&server_domain) {
                                    in_target_block = true;
                                    new_lines.push(line);
                                } else if in_target_block && trimmed.starts_with("reverse_proxy") {
                                    new_lines.push(&new_line);
                                    in_target_block = false;
                                } else if in_target_block && trimmed == "}" {
                                    in_target_block = false;
                                    new_lines.push(line);
                                } else {
                                    new_lines.push(line);
                                }
                            }
                            caddyfile_content = new_lines.join("\n");
                            println!(
                                "{}",
                                format!("    Force-updated {} backend", server).green()
                            );
                        }
                    }
                }
            }
        }

        // Determine Caddyfile path based on server type
        let (caddyfile_path, caddy_data_dir) = if is_unraid {
            (
                "/mnt/user/appdata/caddy/Caddyfile",
                "/mnt/user/appdata/caddy",
            )
        } else {
            ("/opt/caddy/Caddyfile", "/opt/caddy")
        };

        // Ensure directory exists (use sudo for /opt directories)
        let check_dir_cmd = format!("test -d {} && echo exists || echo missing", caddy_data_dir);
        let check_dir_output = ssh.execute(&check_dir_cmd)?;
        let check_dir_result_str = String::from_utf8_lossy(&check_dir_output.stdout);
        let check_dir_result = check_dir_result_str.trim();

        if check_dir_result != "exists" {
            // Try with sudo first (needed for /opt directories)
            let sudo_mkdir_cmd = format!("sudo mkdir -p {}", caddy_data_dir);
            let sudo_output = ssh.execute(&sudo_mkdir_cmd)?;

            if sudo_output.status.success() {
                // Set ownership to current user
                let chown_cmd = format!("sudo chown $USER:$USER {}", caddy_data_dir);
                ssh.execute_success(&chown_cmd)?;
            } else {
                // Fallback: try without sudo
                let mkdir_cmd = format!("mkdir -p {}", caddy_data_dir);
                ssh.execute_success(&mkdir_cmd)?;
            }
        }

        // Remove old Caddyfile if it exists to avoid conflicts
        let remove_old = format!("rm -f {}", caddyfile_path);
        let _ = ssh.execute(&remove_old);

        // Copy Caddyfile to server using SSH heredoc (more reliable than SCP for this)
        // Use a unique delimiter to avoid conflicts
        let delimiter = format!("KEPLER_CADDYFILE_{}", std::process::id());
        let write_cmd = format!(
            "cat > {} << '{}'\n{}\n{}",
            caddyfile_path, delimiter, caddyfile_content, delimiter
        );
        ssh.execute_success(&write_cmd)
            .context("Failed to write Caddyfile to server")?;

        // Verify Caddyfile was written correctly
        let verify_cmd = format!(
            "test -f {} && wc -l {} | awk '{{print $1}}' || echo '0'",
            caddyfile_path, caddyfile_path
        );
        let verify_output = ssh.execute(&verify_cmd)?;
        let line_count = String::from_utf8_lossy(&verify_output.stdout)
            .trim()
            .parse::<usize>()
            .unwrap_or(0);

        if line_count == 0 {
            anyhow::bail!("Caddyfile was not written successfully (0 lines)");
        }

        // Verify domain names are complete (check for truncated domains)
        let escaped_domain = config.base_domain.replace(".", "\\.");
        let domain_check = format!(
            "grep -E '^[a-zA-Z0-9.-]+\\.{}' {} | head -3 || true",
            escaped_domain, caddyfile_path
        );
        let domain_output = ssh.execute(&domain_check)?;
        let domain_check_str = String::from_utf8_lossy(&domain_output.stdout);
        if !domain_check_str.trim().is_empty() {
            println!("{}", "  Domain verification:".cyan());
            for line in domain_check_str.lines().take(3) {
                let domain = line.trim().split_whitespace().next().unwrap_or("");
                if domain.contains(&config.base_domain) && domain.ends_with(&config.base_domain) {
                    println!("{}", format!("    ✓ {}", domain).green());
                } else {
                    println!(
                        "{}",
                        format!("    ⚠ Domain may be truncated: {}", domain).yellow()
                    );
                }
            }
        }

        // Check for duplicate site definitions
        let escaped_domain = config.base_domain.replace(".", "\\.");
        let check_duplicates = format!(
            "grep -E '^[a-zA-Z0-9.-]+\\.{}' {} | sort | uniq -d || true",
            escaped_domain, caddyfile_path
        );
        let dup_check = ssh.execute(&check_duplicates)?;
        let dup_output = String::from_utf8_lossy(&dup_check.stdout);
        if !dup_output.trim().is_empty() {
            println!(
                "{}",
                "  ⚠ Warning: Duplicate site definitions found in Caddyfile:".yellow()
            );
            println!("{}", format!("  {}", dup_output.trim()).yellow());
        }

        println!(
            "{}",
            format!("  ✓ Caddyfile copied ({} lines)", line_count).green()
        );

        // Verify the Caddyfile is accessible inside the container
        // The container mounts /opt/caddy/Caddyfile:/etc/caddy/Caddyfile
        // So we need to check if the file is readable from inside the container
        let container_check =
            "docker exec caddy cat /etc/caddy/Caddyfile 2>&1 | head -5 || echo 'CONTAINER_ERROR'";
        let container_output = ssh.execute(container_check)?;
        let container_result = String::from_utf8_lossy(&container_output.stdout);
        if container_result.contains("CONTAINER_ERROR") || container_result.trim().is_empty() {
            println!(
                "{}",
                "  ⚠ Warning: Could not read Caddyfile from inside container - container may need restart".yellow()
            );
        } else {
            println!("{}", "  ✓ Caddyfile is accessible inside container".green());
        }

        // Show the actual reverse_proxy lines that were written
        let show_backends = format!(
            "grep -E 'reverse_proxy (http|https)://' {} 2>/dev/null | head -10 || true",
            caddyfile_path
        );
        let backends_output = ssh.execute(&show_backends)?;
        if backends_output.status.success() {
            let backends = String::from_utf8_lossy(&backends_output.stdout);
            if !backends.trim().is_empty() {
                println!("{}", "  Backend configurations:".cyan());
                for line in backends.lines().take(10) {
                    if !line.trim().is_empty() {
                        println!("{}", format!("    {}", line.trim()).cyan());
                    }
                }
            }
        }

        // Create environment file on server
        let env_content = config::create_caddy_env(config, &caddy_ip)?;
        let write_env_cmd = format!("cat > /tmp/caddy.env << 'EOF'\n{}\nEOF", env_content);
        ssh.execute_success(&write_env_cmd)?;

        // Try to deploy via Portainer API if available
        // Note: Portainer runs on port 9000, not 80/443, so it's available before Caddy starts
        // Get Portainer client similar to how Traefik does it
        let server_ip = config.get_local_ip(caddy_server);

        // Check for authentication credentials (API key or username/password)
        let portainer_api_key = std::env::var("PORTAINER_API_KEY")
            .ok()
            .or_else(|| crate::config::get_1password_field("PORTAINER_API_KEY"));
        let portainer_user = std::env::var("PORTAINER_USER")
            .ok()
            .or_else(|| crate::config::get_1password_field("PORTAINER_USER"));
        let portainer_password = std::env::var("PORTAINER_PASSWORD")
            .ok()
            .or_else(|| crate::config::get_1password_field("PORTAINER_PASSWORD"));

        let has_auth = portainer_api_key
            .as_deref()
            .map(|k| !k.trim().is_empty())
            .unwrap_or(false)
            || (portainer_user.is_some() && portainer_password.is_some());

        let use_portainer = match (server_ip.as_ref(), has_auth) {
            (Some(ip), true) => {
                // Try HTTPS on 9443 first, fallback to HTTP on 9000
                // Portainer typically runs on 9000 (HTTP) or 9443 (HTTPS)
                let portainer_url = format!("https://{}:9443", ip);
                let portainer_url_http = format!("http://{}:9000", ip);

                // First, check if Portainer is reachable on port 9443 (HTTPS) or 9000 (HTTP)
                println!(
                    "{}",
                    format!("  Checking Portainer availability on {}...", ip).cyan()
                );

                // Test TCP connectivity to port 9443 (HTTPS) first, then 9000 (HTTP)
                let port_check_https = format!(
                    "timeout 3 bash -c 'cat < /dev/null > /dev/tcp/{}/9443' 2>/dev/null && echo 'open' || echo 'closed'",
                    ip
                );
                let port_result_https = ssh.execute(&port_check_https)?;
                let port_status_https_str = String::from_utf8_lossy(&port_result_https.stdout);
                let port_status_https = port_status_https_str.trim();

                let portainer_result = if port_status_https == "open" {
                    println!("{}", "  ✓ Portainer port 9443 (HTTPS) is reachable".green());
                    Some((portainer_url.clone(), "9443 (HTTPS)"))
                } else {
                    // Try HTTP on 9000
                    let port_check_http = format!(
                        "timeout 3 bash -c 'cat < /dev/null > /dev/tcp/{}/9000' 2>/dev/null && echo 'open' || echo 'closed'",
                        ip
                    );
                    let port_result_http = ssh.execute(&port_check_http)?;
                    let port_status_http_str = String::from_utf8_lossy(&port_result_http.stdout);
                    let port_status_http = port_status_http_str.trim();

                    if port_status_http != "open" {
                        println!(
                            "{}",
                            format!(
                                "  ⚠ Portainer ports 9443 and 9000 are not reachable on {}. Deploying via SSH instead.",
                                ip
                            )
                            .yellow()
                        );
                        None
                    } else {
                        println!("{}", "  ✓ Portainer port 9000 (HTTP) is reachable".green());
                        Some((portainer_url_http.clone(), "9000 (HTTP)"))
                    }
                };

                if let Some((final_portainer_url, port_used)) = portainer_result {
                    // Try to connect to Portainer with retry - if it fails, we'll use SSH
                    // Portainer is available at the IP on either 9443 (HTTPS) or 9000 (HTTP)
                    let mut retries = 3;
                    let mut last_error = None;
                    let mut found_endpoint = None;
                    let mut client = None;

                    // First, try to create a client - prefer username/password if available
                    if let (Some(user), Some(pass)) =
                        (portainer_user.as_deref(), portainer_password.as_deref())
                    {
                        println!(
                            "{}",
                            "  Authenticating with Portainer using username/password...".cyan()
                        );
                        match crate::services::portainer::api::PortainerApiClient::new_and_authenticate(
                            &final_portainer_url,
                            portainer_api_key.as_deref(),
                            Some(user),
                            Some(pass),
                        )
                        .await
                        {
                            Ok(c) => {
                                client = Some(c);
                                println!("{}", "  ✓ Authenticated with Portainer using JWT".green());
                            }
                            Err(e) => {
                                println!(
                                    "{}",
                                    format!("  ⚠ Username/password authentication failed: {}", e).yellow()
                                );
                                // Fall back to API key if available
                                if let Some(key) = portainer_api_key.as_deref() {
                                    println!("{}", "  Trying API key authentication...".cyan());
                                    match crate::services::portainer::api::PortainerApiClient::new(
                                        &final_portainer_url,
                                        key,
                                    )
                                    .await
                                    {
                                        Ok(c) => client = Some(c),
                                        Err(e) => {
                                            println!("{}", format!("  ⚠ API key authentication failed: {}", e).yellow());
                                        }
                                    }
                                }
                            }
                        }
                    } else if let Some(key) = portainer_api_key.as_deref() {
                        // Use API key
                        match crate::services::portainer::api::PortainerApiClient::new(
                            &final_portainer_url,
                            key,
                        )
                        .await
                        {
                            Ok(c) => client = Some(c),
                            Err(e) => {
                                println!(
                                    "{}",
                                    format!("  ⚠ API key authentication failed: {}", e).yellow()
                                );
                            }
                        }
                    }

                    let mut client = match client {
                        Some(c) => c,
                        None => {
                            println!(
                                "{}",
                                "  ⚠ No Portainer authentication credentials available".yellow()
                            );
                            // Can't use Portainer, skip to SSH deployment - return None from match arm
                            return Ok(());
                        }
                    };

                    while retries > 0 {
                        match client.find_endpoint(caddy_server).await {
                            Ok(Some(endpoint)) => {
                                println!(
                                    "{}",
                                    format!(
                                        "  ✓ Using Portainer on {} (IP: {}, {}, endpoint: {})",
                                        caddy_server, ip, port_used, endpoint.name
                                    )
                                    .green()
                                );
                                found_endpoint =
                                    Some((final_portainer_url.clone(), client, ip.clone()));
                                break;
                            }
                            Ok(None) => {
                                // Endpoint not found by name - since we're connecting to Portainer at this IP,
                                // we can use any available endpoint or the first one
                                println!(
                                    "{}",
                                    format!(
                                        "  ⚠ Portainer endpoint '{}' not found by name, using first available endpoint...",
                                        caddy_server
                                    )
                                    .yellow()
                                );

                                if let Ok(endpoints) = client.list_endpoints().await {
                                    if !endpoints.is_empty() {
                                        let endpoint = &endpoints[0];
                                        println!(
                                            "{}",
                                            format!(
                                                "  ✓ Using Portainer endpoint '{}' (connecting to {}:{})",
                                                endpoint.name, ip, port_used
                                            )
                                            .green()
                                        );
                                        println!(
                                            "{}",
                                            format!(
                                                "    Note: Endpoint name '{}' doesn't match server '{}', but using it since Portainer is available at {}:{}",
                                                endpoint.name, caddy_server, ip, port_used
                                            )
                                            .cyan()
                                        );
                                        found_endpoint =
                                            Some((final_portainer_url.clone(), client, ip.clone()));
                                        break;
                                    }
                                }

                                // If we can't get endpoints, fall through to error
                                last_error = Some(
                                    "Endpoint not found and no endpoints available".to_string(),
                                );
                                break;
                            }
                            Err(e) => {
                                let error_str = format!("{}", e);
                                // Check if this is a 405 error and we have username/password to try
                                if error_str.contains("405")
                                    || error_str.contains("Method Not Allowed")
                                {
                                    if let (Some(user), Some(pass)) =
                                        (portainer_user.as_deref(), portainer_password.as_deref())
                                    {
                                        println!(
                                        "{}",
                                        "  ⚠ Got 405 error, retrying with username/password JWT authentication...".yellow()
                                    );
                                        // Try authenticating with username/password to get JWT
                                        match crate::services::portainer::api::PortainerApiClient::new_and_authenticate(
                                        &final_portainer_url,
                                        None,
                                        Some(user),
                                        Some(pass),
                                    )
                                    .await
                                    {
                                        Ok(new_client) => {
                                            client = new_client;
                                            println!("{}", "  ✓ Re-authenticated with JWT, retrying...".green());
                                            retries -= 1;
                                            if retries > 0 {
                                                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                                            }
                                            continue;
                                        }
                                        Err(auth_err) => {
                                            last_error = Some(format!("405 error and JWT auth failed: {}", auth_err));
                                            retries -= 1;
                                        }
                                    }
                                    } else {
                                        last_error = Some(error_str);
                                        retries -= 1;
                                    }
                                } else {
                                    last_error = Some(error_str);
                                    retries -= 1;
                                }

                                if retries > 0 {
                                    println!(
                                    "{}",
                                    format!(
                                        "  ⚠ Portainer API connection failed, retrying... ({} attempts left)",
                                        retries
                                    )
                                    .yellow()
                                );
                                    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                                }
                            }
                        }
                    }

                    if let Some(endpoint) = found_endpoint {
                        Some(endpoint)
                    } else {
                        if let Some(ref error) = last_error {
                            println!(
                                "{}",
                                format!(
                                    "  ⚠ Portainer API connection failed after retries: {}. Deploying via SSH instead.",
                                    error
                                )
                                .yellow()
                            );
                        }
                        None
                    }
                } else {
                    None
                }
            }
            _ => {
                println!(
                    "{}",
                    format!(
                        "  ⚠ Portainer not configured for {} (missing IP or API key). Deploying Caddy via SSH instead.",
                        caddy_server
                    )
                    .yellow()
                );
                None
            }
        };

        if let Some((_portainer_url, client, _ip)) = use_portainer {
            println!(
                "{}",
                format!("Deploying Caddy to {} via Portainer...", caddy_server).yellow()
            );

            // Serialize the prepared compose YAML
            let final_compose_content = serde_yaml::to_string(&compose)
                .context("Failed to serialize Caddy compose file")?;

            // Find endpoint for this server
            if let Ok(Some(endpoint)) = client.find_endpoint(caddy_server).await {
                println!(
                    "{}",
                    format!("  Found endpoint: {} (ID: {})", endpoint.name, endpoint.id).cyan()
                );

                // Deploy stack via Portainer API
                let stack_name = "caddy";
                match client
                    .deploy_stack(endpoint.id, stack_name, &final_compose_content)
                    .await
                {
                    Ok(stack_id) => {
                        println!(
                            "{}",
                            format!(
                                "  ✓ Caddy deployed to {} via Portainer (Stack ID: {})",
                                caddy_server, stack_id
                            )
                            .green()
                        );

                        // Wait for Caddy to start
                        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

                        // Continue with verification (skip SSH-based deployment)
                        // Note: Caddyfile and env file still need to be copied via SSH
                        // as Portainer stacks don't handle those files
                        println!("{}", "  ✓ Caddy stack deployed via Portainer".green());

                        // Still need to verify deployment
                        Self::verify_deployment(&ssh, &caddy_ip, config).await?;

                        return Ok(());
                    }
                    Err(e) => {
                        println!(
                            "{}",
                            format!("  ⚠ Portainer API deployment failed: {}", e).yellow()
                        );
                        println!("{}", "  Falling back to SSH-based deployment...".yellow());
                    }
                }
            } else {
                println!(
                    "{}",
                    "  ⚠ Could not find Portainer endpoint, falling back to SSH...".yellow()
                );
            }
        }

        // Fallback: Deploy via SSH using docker compose
        println!("{}", "Stopping existing Caddy (if any)...".yellow());
        let _ = container_manager
            .compose_down(&compose_cmd, &compose_file)
            .await;

        // Verify build context exists if using custom build
        if use_custom_build {
            let server_dockerfile_dir = format!("{}/caddy", compose_dir);
            let verify_context = format!(
                "test -d {} && test -f {}/Dockerfile && echo 'ok' || echo 'missing'",
                server_dockerfile_dir, server_dockerfile_dir
            );
            let context_check = ssh.execute(&verify_context)?;
            let context_stdout = String::from_utf8_lossy(&context_check.stdout);
            if context_stdout.trim() != "ok" {
                anyhow::bail!(
                    "Build context directory {} or Dockerfile is missing before deployment",
                    server_dockerfile_dir
                );
            }
            println!("{}", "  ✓ Build context verified".green());
        }

        // Deploy Caddy via SSH
        println!("{}", "Starting Caddy via SSH...".yellow());
        container_manager
            .compose_up(&compose_cmd, &compose_file, Some("/tmp/caddy.env"))
            .await?;

        // Wait for startup
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

        // Note: With custom bridge network, host.docker.internal should work automatically
        // No need for manual routing configuration

        // Verify deployment
        Self::verify_deployment(&ssh, &caddy_ip, config).await?;

        // Test backend connectivity
        Self::test_backend_connectivity(&ssh, config).await?;

        // Extract domains from the deployed Caddyfile on the server (not the template)
        // This ensures we get the actual domains that are configured, after all updates
        println!("{}", "Extracting domains from deployed Caddyfile...".cyan());
        let (caddyfile_path, _) = if is_unraid {
            (
                "/mnt/user/appdata/caddy/Caddyfile",
                "/mnt/user/appdata/caddy",
            )
        } else {
            ("/opt/caddy/Caddyfile", "/opt/caddy")
        };

        let read_caddyfile_cmd = format!("cat {}", caddyfile_path);
        let caddyfile_output = ssh.execute(&read_caddyfile_cmd)?;
        let domains = if caddyfile_output.status.success() {
            let caddyfile_content = String::from_utf8_lossy(&caddyfile_output.stdout);
            let extracted = Self::extract_domains_from_caddyfile(&caddyfile_content, config)?;
            if !extracted.is_empty() {
                println!(
                    "{}",
                    format!(
                        "  Extracted {} domain(s) from deployed Caddyfile:",
                        extracted.len()
                    )
                    .cyan()
                );
                for domain in &extracted {
                    println!("{}", format!("    - {}", domain).cyan());
                }
            } else {
                println!(
                    "{}",
                    "  ⚠ No domains extracted from deployed Caddyfile".yellow()
                );
            }
            Some(extracted)
        } else {
            println!(
                "{}",
                format!(
                    "  ⚠ Could not read deployed Caddyfile at {}",
                    caddyfile_path
                )
                .yellow()
            );
            None
        };

        if let Some(ref domains_vec) = domains {
            if !domains_vec.is_empty() {
                // Create DNS records in three places for seamless access:
                // 1. Cloudflare (for public internet access)
                // 2. AdGuard Home (for local network access) - handled below
                // 3. Tailscale (for Tailscale network access)

                // Cloudflare DNS (public internet access)
                // All domains should point to the Caddy server IP since Caddy is the reverse proxy
                if let Some(cf_token) =
                    crate::services::cloudflare::CloudflareService::get_cloudflare_token()
                {
                    println!(
                        "{}",
                        "Creating Cloudflare DNS A records (public internet access)...".yellow()
                    );
                    // Use the server's local IP (where Caddy is accessible)
                    let server_ip = config
                        .get_local_ip(caddy_server)
                        .unwrap_or_else(|| target_host.clone());
                    println!(
                        "{}",
                        format!(
                            "  Using IP {} for DNS records (Caddy server: {})",
                            server_ip, caddy_server
                        )
                        .cyan()
                    );
                    println!(
                        "{}",
                        format!(
                            "  Creating DNS records for {} domain(s):",
                            domains_vec.len()
                        )
                        .cyan()
                    );
                    for domain in domains_vec {
                        println!("{}", format!("    - {}", domain).cyan());
                    }
                    if let Err(e) =
                        crate::services::cloudflare::CloudflareService::create_caddy_dns_records(
                            domains_vec,
                            &server_ip,
                            &cf_token,
                        )
                        .await
                    {
                        println!(
                            "{}",
                            format!("  ⚠ Failed to create Cloudflare DNS records: {}", e).red()
                        );
                        println!("{}", "  Full error details:".yellow());
                        println!("{}", format!("    {}", e).yellow());
                    } else {
                        println!(
                            "{}",
                            "  ✓ Cloudflare DNS records created successfully".green()
                        );
                    }

                    // Automatically configure email forwarding for the domain
                    // This ensures emails like admin@scottkey.me forward to the real email
                    println!("{}", "Configuring Cloudflare email forwarding...".yellow());
                    // Use the ACME email (which already prioritizes base_email/user_email)
                    let forwarding_email = config.caddy_acme_email.clone();

                    let email_forwarding_success =
                        crate::services::cloudflare::CloudflareService::configure_email_forwarding(
                            &config.base_domain,
                            &forwarding_email,
                            &cf_token,
                        )
                        .await;

                    if let Err(e) = email_forwarding_success {
                        println!(
                            "{}",
                            format!("  ⚠ Failed to configure email forwarding: {}", e).yellow()
                        );
                        println!(
                            "{}",
                            "  You can manually configure it later with: kepler setup cloudflare"
                                .yellow()
                        );

                        // If email forwarding fails, we must use the real email for ACME
                        // Check if the current ACME email is domain-based (e.g., admin@scottkey.me)
                        let domain_email_pattern = format!("@{}", config.base_domain);
                        if config.caddy_acme_email.contains(&domain_email_pattern) {
                            // Get the real email (base_email or user_email)
                            let real_email = config
                                .base_email
                                .clone()
                                .or_else(|| config.user_email.clone());

                            if let Some(real_email) = real_email {
                                println!(
                                    "{}",
                                    format!("  ⚠ Email forwarding failed - updating Caddyfile to use real email: {}", real_email).yellow()
                                );
                                println!(
                                    "{}",
                                    "  This ensures Let's Encrypt can send certificate expiration notices".cyan()
                                );

                                // Update the Caddyfile on the server to use the real email
                                let (caddyfile_path, _) = if is_unraid {
                                    (
                                        "/mnt/user/appdata/caddy/Caddyfile",
                                        "/mnt/user/appdata/caddy",
                                    )
                                } else {
                                    ("/opt/caddy/Caddyfile", "/opt/caddy")
                                };

                                // Read current Caddyfile
                                let read_cmd = format!("cat {}", caddyfile_path);
                                let caddyfile_output = ssh.execute(&read_cmd)?;
                                if caddyfile_output.status.success() {
                                    let mut caddyfile_content =
                                        String::from_utf8_lossy(&caddyfile_output.stdout)
                                            .to_string();

                                    // Replace the email in the global options block
                                    let email_pattern = format!(
                                        r"email\s+{}",
                                        regex::escape(&config.caddy_acme_email)
                                    );
                                    if let Ok(re) = Regex::new(&email_pattern) {
                                        caddyfile_content = re
                                            .replace_all(
                                                &caddyfile_content,
                                                &format!("email {}", real_email),
                                            )
                                            .to_string();

                                        // Write updated Caddyfile back
                                        let temp_file = format!(
                                            "/tmp/caddyfile_email_update_{}",
                                            std::process::id()
                                        );
                                        let write_cmd = format!(
                                            "cat > {} << 'KEPLER_EOF'\n{}\nKEPLER_EOF",
                                            temp_file, caddyfile_content
                                        );
                                        ssh.execute_success(&write_cmd)?;

                                        // Copy to actual location
                                        let copy_cmd = format!(
                                            "sudo cp {} {} && sudo chmod 644 {}",
                                            temp_file, caddyfile_path, caddyfile_path
                                        );
                                        ssh.execute_success(&copy_cmd)?;

                                        // Clean up temp file
                                        let _ = ssh.execute(&format!("rm -f {}", temp_file));

                                        // Restart Caddy to pick up the new email
                                        println!(
                                            "{}",
                                            "  Restarting Caddy to apply email change...".cyan()
                                        );
                                        let restart_cmd =
                                            "docker restart caddy 2>/dev/null || true";
                                        ssh.execute(restart_cmd)?;
                                        tokio::time::sleep(tokio::time::Duration::from_secs(3))
                                            .await;
                                        println!(
                                            "{}",
                                            format!(
                                                "  ✓ Caddyfile updated to use email: {}",
                                                real_email
                                            )
                                            .green()
                                        );
                                    }
                                }
                            } else {
                                println!(
                                    "{}",
                                    "  ⚠ No real email found in config (base_email/user_email) - ACME will use domain email".yellow()
                                );
                            }
                        }
                    } else {
                        println!(
                            "{}",
                            format!(
                                "  ✓ Email forwarding configured: *@{} → {}",
                                config.base_domain, forwarding_email
                            )
                            .green()
                        );
                    }
                } else {
                    println!(
                        "{}",
                        "  ⚠ CF_DNS_API_TOKEN not set, skipping Cloudflare DNS record creation"
                            .yellow()
                    );
                }

                // Tailscale DNS (Tailscale network access)
                if let Ok(ts_api_key) = std::env::var("TAILSCALE_API_KEY") {
                    println!(
                        "{}",
                        "Creating Tailscale DNS A records (Tailscale network access)...".yellow()
                    );
                    if let Err(e) = TailscaleService::create_caddy_dns_records(
                        config,
                        domains_vec,
                        caddy_server,
                        &ts_api_key,
                    )
                    .await
                    {
                        println!(
                            "{}",
                            format!("  ⚠ Failed to create Tailscale DNS records: {}", e).yellow()
                        );
                    }
                } else {
                    println!(
                        "{}",
                        "  ⚠ TAILSCALE_API_KEY not set, skipping Tailscale DNS record creation"
                            .yellow()
                    );
                }
            }
        }

        // Setup DNS via AdGuard Home (pass extracted domains)
        // Use the server's local IP for DNS rewrites, not the container IP
        // Get the server IP (this is the IP where Caddy is accessible, not the container IP)
        // Note: server_ip from line 94 is a String, but it may be shadowed, so re-fetch it
        let dns_ip = config
            .get_local_ip(caddy_server)
            .unwrap_or_else(|| target_host.clone());
        println!(
            "{}",
            format!("Setting up AdGuard DNS rewrites using IP: {}", dns_ip).cyan()
        );
        if let Some(ref domains_vec) = domains {
            println!(
                "{}",
                format!(
                    "  Configuring DNS rewrites for {} domain(s)",
                    domains_vec.len()
                )
                .cyan()
            );
        } else {
            println!(
                "{}",
                "  ⚠ No domains provided for AdGuard DNS setup".yellow()
            );
        }
        if let Err(e) = Self::setup_caddy_dns(
            config,
            caddy_server,
            &dns_ip,
            &target_host,
            domains.as_deref(),
        )
        .await
        {
            println!(
                "{}",
                format!("  ⚠ Failed to setup AdGuard DNS: {}", e).red()
            );
            println!("{}", "  Full error details:".yellow());
            println!("{}", format!("    {}", e).yellow());
            // Don't fail deployment if DNS setup fails, but log it clearly
        }

        // Final verification - ensure Caddy is actually running before reporting success
        println!("{}", "\n  Final deployment verification...".cyan());
        Self::verify_deployment(&ssh, &caddy_ip, config).await?;

        // Extract and display configured URLs from Caddyfile
        // Use the server's local IP for accessing Caddy, not the container IP
        let server_ip = config
            .get_local_ip(caddy_server)
            .unwrap_or_else(|| target_host.clone());

        println!("{}", "✓ Caddy deployed successfully".green());
        println!(
            "{}",
            format!("  Caddy HTTP:  http://{} (redirects to HTTPS)", server_ip).cyan()
        );
        println!("{}", format!("  Caddy HTTPS: https://{}", server_ip).cyan());
        println!(
            "{}",
            format!(
                "  AdGuard DNS: caddy.{} → {}",
                config.base_domain, server_ip
            )
            .cyan()
        );

        // List all configured services from Caddyfile
        println!("{}", "\n  Configured services:".cyan());
        Self::list_configured_services(&ssh, config).await?;

        // Verify services are accessible (for non-Unraid deployments)
        if !is_unraid {
            println!("{}", "\n  Verifying service accessibility...".cyan());
            Self::verify_services_accessible(&ssh, config, &caddy_ip).await?;
        }

        cleanup_ssh(&ctx.ssh_key, config)?;
        Ok(())
    }

    /// Verify that services exposed by Caddy are accessible
    async fn verify_services_accessible(
        ssh: &SshClient,
        config: &Config,
        caddy_ip: &str,
    ) -> Result<()> {
        // First, verify Caddy container is running and healthy
        let health_check =
            "docker ps --filter name=caddy --format '{{.Status}}' 2>/dev/null | head -1";
        let health_output = ssh.execute(health_check)?;
        let health_status = String::from_utf8_lossy(&health_output.stdout);

        if !health_status.contains("Up") && !health_status.contains("running") {
            println!(
                "{}",
                "  ⚠ Caddy container is not running - skipping service verification".yellow()
            );
            return Ok(());
        }

        // Wait a bit for Caddy to be fully ready
        println!("{}", "  Waiting for Caddy to be ready...".cyan());
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

        // Determine Caddyfile path
        let unraid_path = "/mnt/user/appdata/caddy/Caddyfile";
        let debian_path = "/opt/caddy/Caddyfile";
        let check_unraid = format!("test -f {} && echo 'unraid' || echo 'debian'", unraid_path);
        let path_check = ssh.execute(&check_unraid)?;
        let path_result_str = String::from_utf8_lossy(&path_check.stdout);
        let path_result = path_result_str.trim();
        let caddyfile_path = if path_result == "unraid" {
            unraid_path
        } else {
            debian_path
        };

        // Extract domains from Caddyfile
        let extract_cmd = format!(
            "grep -E '^[a-zA-Z0-9.-]+\\.{}' {} 2>/dev/null | grep -v '^#' | sed 's/{{.*//' | sed 's/#.*//' | sed 's/^[[:space:]]*//' | sed 's/[[:space:]]*$//' | sort -u || true",
            config.base_domain.replace(".", "\\."),
            caddyfile_path
        );

        let domains_output = ssh.execute(&extract_cmd)?;
        let domains_str = String::from_utf8_lossy(&domains_output.stdout);
        let domains: Vec<&str> = domains_str
            .lines()
            .filter(|d| !d.trim().is_empty())
            .collect();

        if domains.is_empty() {
            println!("{}", "  ⚠ No domains found in Caddyfile".yellow());
            return Ok(());
        }

        // Test from inside the Caddy container or via localhost (more reliable)
        // First try localhost, then fall back to IP with Host header
        for domain in &domains {
            let domain = domain.trim();

            // Test HTTP via localhost first (most reliable)
            let http_test_localhost = format!(
                "curl -s -o /dev/null -w '%{{http_code}}' --connect-timeout 3 --max-time 5 -H 'Host: {}' http://localhost:80 2>/dev/null || echo '000'",
                domain
            );
            let http_result = ssh.execute(&http_test_localhost)?;
            let http_code_str = String::from_utf8_lossy(&http_result.stdout);
            let http_code = http_code_str.trim();

            // Test HTTPS via localhost (may fail if certs not ready, that's OK)
            let https_test_localhost = format!(
                "curl -k -s -o /dev/null -w '%{{http_code}}' --connect-timeout 3 --max-time 5 -H 'Host: {}' https://localhost:443 2>/dev/null || echo '000'",
                domain
            );
            let https_result = ssh.execute(&https_test_localhost)?;
            let https_code_str = String::from_utf8_lossy(&https_result.stdout);
            let https_code = https_code_str.trim();

            // If localhost failed, try via Caddy IP with Host header
            let (final_http_code, final_https_code) = if http_code == "000" && https_code == "000" {
                let http_test_ip = format!(
                    "curl -s -o /dev/null -w '%{{http_code}}' --connect-timeout 3 --max-time 5 -H 'Host: {}' http://{}:80 2>/dev/null || echo '000'",
                    domain, caddy_ip
                );
                let http_result_ip = ssh.execute(&http_test_ip)?;
                let http_code_ip_str = String::from_utf8_lossy(&http_result_ip.stdout);
                let http_code_ip = http_code_ip_str.trim().to_string();

                let https_test_ip = format!(
                    "curl -k -s -o /dev/null -w '%{{http_code}}' --connect-timeout 3 --max-time 5 -H 'Host: {}' https://{}:443 2>/dev/null || echo '000'",
                    domain, caddy_ip
                );
                let https_result_ip = ssh.execute(&https_test_ip)?;
                let https_code_ip_str = String::from_utf8_lossy(&https_result_ip.stdout);
                let https_code_ip = https_code_ip_str.trim().to_string();

                (http_code_ip, https_code_ip)
            } else {
                (http_code.to_string(), https_code.to_string())
            };

            // Evaluate results
            if final_https_code == "200" || final_https_code == "301" || final_https_code == "302" {
                println!(
                    "{}",
                    format!("  ✓ {} (HTTPS: {})", domain, final_https_code).green()
                );
            } else if final_http_code == "301" || final_http_code == "302" {
                println!(
                    "{}",
                    format!(
                        "  ✓ {} (HTTP redirects, HTTPS: {})",
                        domain, final_https_code
                    )
                    .yellow()
                );
            } else if final_http_code == "000" && final_https_code == "000" {
                // Check if curl is available
                let curl_check = "which curl >/dev/null 2>&1 && echo 'ok' || echo 'missing'";
                let curl_result = ssh.execute(curl_check)?;
                let curl_status = String::from_utf8_lossy(&curl_result.stdout);

                if curl_status.trim() == "missing" {
                    println!(
                        "{}",
                        format!("  ⚠ {} - curl not available on server, cannot test", domain)
                            .yellow()
                    );
                } else {
                    // Check if Caddy is actually listening
                    let port_check = "docker exec caddy netstat -tuln 2>/dev/null | grep -E ':(80|443) ' || ss -tuln 2>/dev/null | grep -E ':(80|443) ' || echo 'no ports'";
                    let port_result = ssh.execute(port_check)?;
                    let port_status = String::from_utf8_lossy(&port_result.stdout);

                    if port_status.contains(":80") || port_status.contains(":443") {
                        println!(
                            "{}",
                            format!(
                                "  ⚠ {} (HTTPS: {}, HTTP: {}) - Caddy is running but service may not be configured yet",
                                domain, final_https_code, final_http_code
                            ).yellow()
                        );
                    } else {
                        println!(
                            "{}",
                            format!(
                                "  ✗ {} (HTTPS: {}, HTTP: {}) - Caddy may not be listening on ports 80/443",
                                domain, final_https_code, final_http_code
                            ).red()
                        );
                    }
                }
            } else {
                println!(
                    "{}",
                    format!(
                        "  ⚠ {} (HTTPS: {}, HTTP: {}) - Service may be starting or certificate not ready",
                        domain, final_https_code, final_http_code
                    ).yellow()
                );
            }
        }

        Ok(())
    }

    /// Verify Caddy deployment is working
    async fn verify_deployment(ssh: &SshClient, caddy_ip: &str, config: &Config) -> Result<()> {
        println!("{}", "Verifying Caddy deployment...".yellow());

        // Wait for container to start with retries
        let max_retries = 10;
        let mut container_running = false;

        for attempt in 1..=max_retries {
            let ps_cmd = "docker ps --filter name=caddy --format '{{.Names}}\t{{.Status}}'";
            let ps_output = ssh.execute(ps_cmd)?;

            if ps_output.status.success() {
                let stdout = String::from_utf8_lossy(&ps_output.stdout);
                if stdout.contains("caddy") && (stdout.contains("Up") || stdout.contains("running"))
                {
                    println!("{}", "  ✓ Caddy container is running".green());
                    container_running = true;
                    break;
                }
            }

            if attempt < max_retries {
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            }
        }

        if !container_running {
            // Check if container exists but is stopped/exited
            let ps_all_cmd = "docker ps -a --filter name=caddy --format '{{.Names}}\t{{.Status}}\t{{.ExitCode}}'";
            let ps_all_output = ssh.execute(ps_all_cmd)?;
            if ps_all_output.status.success() {
                let stdout = String::from_utf8_lossy(&ps_all_output.stdout);
                if stdout.contains("caddy") {
                    println!(
                        "{}",
                        "  ⚠ Caddy container exists but is not running".yellow()
                    );

                    // Get detailed status
                    let status_lines: Vec<&str> =
                        stdout.lines().filter(|l| l.contains("caddy")).collect();
                    if !status_lines.is_empty() {
                        println!(
                            "{}",
                            format!("  Container status: {}", status_lines[0]).yellow()
                        );
                    }

                    // Check exit code if container exited
                    if stdout.contains("Exited") {
                        let exit_code_cmd = "docker inspect caddy --format '{{.State.ExitCode}}' 2>/dev/null || echo 'unknown'";
                        let exit_code_output = ssh.execute(exit_code_cmd)?;
                        let exit_code = String::from_utf8_lossy(&exit_code_output.stdout)
                            .trim()
                            .to_string();
                        println!("{}", format!("  Exit code: {}", exit_code).yellow());
                    }

                    // Get recent logs to diagnose the issue
                    println!("{}", "  Recent container logs:".yellow());
                    let logs_cmd = "docker logs caddy 2>&1 | tail -30";
                    let logs_output = ssh.execute(logs_cmd)?;
                    if logs_output.status.success() {
                        let logs = String::from_utf8_lossy(&logs_output.stdout);
                        let error_lines: Vec<&str> = logs
                            .lines()
                            .filter(|l| {
                                let lower = l.to_lowercase();
                                lower.contains("error")
                                    || lower.contains("fatal")
                                    || lower.contains("panic")
                            })
                            .take(10)
                            .collect();
                        if !error_lines.is_empty() {
                            for line in error_lines {
                                println!("{}", format!("    {}", line).red());
                            }
                        } else {
                            // Show last few lines even if no errors
                            let last_lines: Vec<&str> = logs.lines().rev().take(5).collect();
                            for line in last_lines.iter().rev() {
                                println!("{}", format!("    {}", line).yellow());
                            }
                        }
                    }

                    println!("{}", "  Check full logs with: docker logs caddy".yellow());
                } else {
                    println!("{}", "  ✗ Caddy container not found".red());
                }
            } else {
                println!("{}", "  ✗ Failed to check Caddy container status".red());
            }
            anyhow::bail!("Caddy container is not running. Deployment verification failed.");
        }

        // Check logs for errors
        let logs_cmd = "docker logs caddy 2>&1 | tail -20";
        let logs_output = ssh.execute(logs_cmd)?;
        if logs_output.status.success() {
            let logs = String::from_utf8_lossy(&logs_output.stdout);
            if logs.contains("error") || logs.contains("Error") || logs.contains("ERROR") {
                println!("{}", "  ⚠ Potential errors in Caddy logs:".yellow());
                let error_lines: Vec<&str> = logs
                    .lines()
                    .filter(|l| l.to_lowercase().contains("error"))
                    .take(5)
                    .collect();
                if !error_lines.is_empty() {
                    println!("{}", format!("  {}", error_lines.join("\n  ")).yellow());

                    // Check for Cloudflare DNS zone detection errors
                    if logs.contains("expected 1 zone, got 0") {
                        println!();
                        println!(
                            "{}",
                            "  ⚠ Cloudflare DNS Zone Detection Issue Detected:".yellow()
                        );
                        println!(
                            "{}",
                            "    The Cloudflare DNS plugin is incorrectly detecting the zone."
                                .yellow()
                        );
                        println!(
                            "{}",
                            "    This is a known issue with certain TLDs (like .dev).".yellow()
                        );
                        println!();
                        println!(
                            "{}",
                            "    Attempting automatic fallback to HTTP-01 challenge...".cyan()
                        );

                        // Automatically fallback to HTTP-01 by removing DNS-01 challenges
                        if let Err(e) = Self::fallback_to_http01_challenge(&ssh, config).await {
                            println!(
                                "{}",
                                format!("  ⚠ Failed to fallback to HTTP-01: {}", e).yellow()
                            );
                            println!();
                            println!("{}", "    Manual Solutions:".cyan());
                            println!("{}", "    1. Verify the zone exists in Cloudflare and the API token has access".cyan());
                            println!(
                                "{}",
                                "    2. Ensure the API token has 'Zone → DNS → Edit' permissions"
                                    .cyan()
                            );
                            println!(
                                "{}",
                                "    3. The plugin should auto-detect your base domain as the zone"
                                    .cyan()
                            );
                            println!();
                        } else {
                            println!("{}", "  ✓ Fallback to HTTP-01 challenge completed".green());
                            println!("{}", "  ✓ Restarting Caddy to apply changes...".cyan());
                            // Restart Caddy to pick up the new Caddyfile
                            let restart_cmd = "docker restart caddy 2>/dev/null || true";
                            ssh.execute(restart_cmd)?;
                            tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
                            println!("{}", "  ✓ Caddy restarted - services should be accessible via HTTP-01 challenge".green());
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
            }
        }

        // Verify container is accessible
        let test_cmd = format!(
            "curl -s -o /dev/null -w '%{{http_code}}' http://{}:80 || echo 'failed'",
            caddy_ip
        );
        let test_output = ssh.execute(&test_cmd)?;
        if test_output.status.success() {
            let stdout = String::from_utf8_lossy(&test_output.stdout);
            let status = stdout.trim();
            if status != "failed" && status != "000" {
                println!(
                    "{}",
                    format!("  ✓ Caddy HTTP endpoint responding (status: {})", status).green()
                );
            }
        }

        println!("{}", "  ✓ Deployment verification complete".green());
        Ok(())
    }

    /// Discover UI paths on servers by testing connectivity and following redirects
    /// Returns a map of server names to their discovered backend URLs
    async fn discover_server_ui_paths(
        ssh: &SshClient,
        config: &Config,
    ) -> Result<std::collections::HashMap<String, String>> {
        let mut discovered = std::collections::HashMap::new();
        println!("{}", "Discovering UI paths on servers...".yellow());

        // Build list of servers to discover from config
        // Only discover servers that are NOT the Caddy server itself
        let mut servers = Vec::new();
        let caddy_server = config.caddy_server.as_deref();

        for server_name in &config.servers {
            // Skip the Caddy server itself (we'll discover Portainer separately)
            if Some(server_name.as_str()) == caddy_server {
                continue;
            }

            if let Some(server_config) = config.get_server_config(server_name) {
                if let Some(local_ip) = &server_config.local_ip {
                    servers.push((local_ip.as_str(), server_name.as_str()));
                }
            }
        }

        // Unraid web UI typically runs on port 80 (HTTP), so test that first
        // Also test common web server ports (reduced list for faster discovery)
        let common_ports = vec![80, 443, 8443, 9000];

        for (ip, name) in &servers {
            println!("{}", format!("  Testing {} ({})...", name, ip).cyan());

            // First, test ping
            let ping_cmd = format!("ping -c 1 -W 2 {} 2>&1 | grep -E '(1 received|1 packets received)' || echo 'unreachable'", ip);
            let ping_output = ssh.execute(&ping_cmd)?;
            let ping_result = String::from_utf8_lossy(&ping_output.stdout);

            if ping_result.contains("unreachable") {
                println!("{}", format!("    ⚠ {} is not reachable", ip).yellow());
                continue;
            } else {
                println!("{}", format!("    ✓ {} is reachable", ip).green());
            }

            let mut found_services = Vec::new();

            // Check if this is a Proxmox server - test HTTPS on port 8006
            let is_proxmox = config
                .get_server_config(name)
                .map(|sc| matches!(sc.server_type, crate::config::ServerType::Proxmox))
                .unwrap_or(false);

            if is_proxmox {
                // Test HTTPS on port 8006 for Proxmox (reduced timeout for faster discovery)
                let https_test = format!(
                    "curl -k -s -L -I -w '\\nHTTP_CODE:%{{http_code}}\\nFINAL_URL:%{{url_effective}}' --max-time 2 --connect-timeout 1 https://{}:8006 2>&1",
                    ip
                );
                let https_output = ssh.execute(&https_test)?;
                let https_result = String::from_utf8_lossy(&https_output.stdout);

                if https_result.contains("HTTP/")
                    && !https_result.contains("Connection refused")
                    && !https_result.contains("timeout")
                {
                    let status_code = https_result
                        .lines()
                        .find(|l| l.starts_with("HTTP_CODE:"))
                        .and_then(|l| l.strip_prefix("HTTP_CODE:"))
                        .unwrap_or("");

                    if !status_code.is_empty()
                        && (status_code.starts_with("2") || status_code.starts_with("3"))
                    {
                        let backend_url = format!("https://{}:8006", ip);
                        discovered.insert(name.to_string(), backend_url.clone());
                        found_services.push(format!("HTTPS {}:8006 → Status: {}", ip, status_code));
                        println!(
                            "{}",
                            format!("    ✓ HTTPS {}:8006 → Status: {}", ip, status_code).green()
                        );
                    }
                }
                continue; // Skip common ports for Proxmox
            }

            // Check if this is an OPNsense server - test HTTPS on port 443
            let is_opnsense = config
                .get_server_config(name)
                .map(|sc| matches!(sc.server_type, crate::config::ServerType::OPNsense))
                .unwrap_or(false);

            if is_opnsense {
                // Get OPNsense config to determine port and HTTPS usage
                let opnsense_port = config
                    .get_server_config(name)
                    .and_then(|sc| sc.opnsense.as_ref())
                    .and_then(|opn| opn.port)
                    .unwrap_or(443);
                let use_https = config
                    .get_server_config(name)
                    .and_then(|sc| sc.opnsense.as_ref())
                    .and_then(|opn| opn.use_https)
                    .unwrap_or(true); // Default to HTTPS

                if use_https {
                    // Test HTTPS on configured port (default 443)
                    let https_test = format!(
                        "curl -k -s -L -I -w '\\nHTTP_CODE:%{{http_code}}\\nFINAL_URL:%{{url_effective}}' --max-time 2 --connect-timeout 1 https://{}:{} 2>&1",
                        ip, opnsense_port
                    );
                    let https_output = ssh.execute(&https_test)?;
                    let https_result = String::from_utf8_lossy(&https_output.stdout);

                    if https_result.contains("HTTP/")
                        && !https_result.contains("Connection refused")
                        && !https_result.contains("timeout")
                    {
                        let status_code = https_result
                            .lines()
                            .find(|l| l.starts_with("HTTP_CODE:"))
                            .and_then(|l| l.strip_prefix("HTTP_CODE:"))
                            .unwrap_or("");

                        if !status_code.is_empty()
                            && (status_code.starts_with("2") || status_code.starts_with("3"))
                        {
                            let backend_url = format!("https://{}:{}", ip, opnsense_port);
                            discovered.insert(name.to_string(), backend_url.clone());
                            found_services.push(format!(
                                "HTTPS {}:{} → Status: {}",
                                ip, opnsense_port, status_code
                            ));
                            println!(
                                "{}",
                                format!(
                                    "    ✓ HTTPS {}:{} → Status: {}",
                                    ip, opnsense_port, status_code
                                )
                                .green()
                            );
                        }
                    }
                } else {
                    // Use HTTP
                    let backend_url = format!("http://{}:{}", ip, opnsense_port);
                    discovered.insert(name.to_string(), backend_url.clone());
                    found_services.push(format!("HTTP {}:{}", ip, opnsense_port));
                    println!("{}", format!("    ✓ HTTP {}:{}", ip, opnsense_port).green());
                }
                continue; // Skip common ports for OPNsense
            }

            // Test each common port
            for port in &common_ports {
                // Test HTTP with verbose redirect following (reduced timeout for faster discovery)
                let http_test = format!(
                    "curl -s -L -I -w '\\nHTTP_CODE:%{{http_code}}\\nFINAL_URL:%{{url_effective}}\\nREDIRECT_COUNT:%{{num_redirects}}' --max-time 2 --max-redirs 3 --connect-timeout 1 http://{}:{} 2>&1",
                    ip, port
                );
                let http_output = ssh.execute(&http_test)?;
                let http_result = String::from_utf8_lossy(&http_output.stdout);

                if http_result.contains("HTTP/")
                    && !http_result.contains("Connection refused")
                    && !http_result.contains("timeout")
                {
                    let status_code = http_result
                        .lines()
                        .find(|l| l.starts_with("HTTP_CODE:"))
                        .and_then(|l| l.strip_prefix("HTTP_CODE:"))
                        .unwrap_or("");

                    let final_url = http_result
                        .lines()
                        .find(|l| l.starts_with("FINAL_URL:"))
                        .and_then(|l| l.strip_prefix("FINAL_URL:"))
                        .unwrap_or("");

                    // Extract Location headers to show redirect chain
                    let locations: Vec<&str> = http_result
                        .lines()
                        .filter(|l| l.to_lowercase().starts_with("location:"))
                        .map(|l| l.split_once(':').map(|(_, v)| v.trim()).unwrap_or(""))
                        .collect();

                    if !status_code.is_empty()
                        && (status_code.starts_with("2") || status_code.starts_with("3"))
                    {
                        let backend_url = format!("http://{}:{}", ip, port);
                        found_services.push(backend_url.clone());

                        // Special handling for AdGuard Home on port 80
                        if *port == 80 {
                            // Check if this IP matches AdGuard's local_ip or if server name is "adguard"
                            let is_adguard = *name == "adguard"
                                || config
                                    .adguard_config
                                    .local_ip
                                    .as_ref()
                                    .map(|adguard_ip| {
                                        // Extract IP from "IP:PORT" format if present
                                        adguard_ip.split(':').next().unwrap_or(adguard_ip) == *ip
                                    })
                                    .unwrap_or(false);

                            if is_adguard {
                                // Map to "adguard" instead of server name
                                discovered.insert("adguard".to_string(), backend_url.clone());
                                println!(
                                    "{}",
                                    format!(
                                        "    ✓ AdGuard Home detected on {}:{} → Status: {}",
                                        ip, port, status_code
                                    )
                                    .green()
                                );
                                continue; // Skip normal server name mapping
                            }
                        }

                        // Check if this is an Unraid server - prefer HTTPS on 443 for Unraid
                        let is_unraid = config
                            .get_server_config(name)
                            .map(|sc| matches!(sc.server_type, crate::config::ServerType::Unraid))
                            .unwrap_or(false);

                        let name_str = name.to_string();
                        // For Unraid servers, only use HTTP on port 80 if we haven't found HTTPS on 443 yet
                        // For other servers, prefer HTTP on port 80
                        if !is_unraid {
                            if !discovered.contains_key(&name_str) || *port == 80 {
                                discovered.insert(name_str, backend_url.clone());
                            }
                        } else {
                            // For Unraid, only use HTTP if we haven't found anything yet
                            // We'll prefer HTTPS on 443 when we test it
                            if !discovered.contains_key(&name_str) {
                                discovered.insert(name_str, backend_url.clone());
                            }
                        }
                        println!(
                            "{}",
                            format!("    ✓ HTTP {}:{} → Status: {}", ip, port, status_code).green()
                        );
                        if !locations.is_empty() {
                            for (i, loc) in locations.iter().enumerate() {
                                println!("{}", format!("      Redirect {}: {}", i + 1, loc).cyan());
                            }
                        }
                        if !final_url.is_empty() && final_url != format!("http://{}:{}", ip, port) {
                            println!("{}", format!("      Final URL: {}", final_url).cyan());
                        }
                    }
                }

                // Test HTTPS (always test port 443, and also test HTTPS on other ports)
                if *port == 443 || *port != 80 {
                    let https_test = format!(
                        "curl -s -L -k -I -w '\\nHTTP_CODE:%{{http_code}}\\nFINAL_URL:%{{url_effective}}\\nREDIRECT_COUNT:%{{num_redirects}}' --max-time 2 --max-redirs 3 --connect-timeout 1 https://{}:{} 2>&1",
                        ip, port
                    );
                    let https_output = ssh.execute(&https_test)?;
                    let https_result = String::from_utf8_lossy(&https_output.stdout);

                    if https_result.contains("HTTP/")
                        && !https_result.contains("Connection refused")
                        && !https_result.contains("timeout")
                    {
                        let status_code = https_result
                            .lines()
                            .find(|l| l.starts_with("HTTP_CODE:"))
                            .and_then(|l| l.strip_prefix("HTTP_CODE:"))
                            .unwrap_or("");

                        let final_url = https_result
                            .lines()
                            .find(|l| l.starts_with("FINAL_URL:"))
                            .and_then(|l| l.strip_prefix("FINAL_URL:"))
                            .unwrap_or("");

                        let locations: Vec<&str> = https_result
                            .lines()
                            .filter(|l| l.to_lowercase().starts_with("location:"))
                            .map(|l| l.split_once(':').map(|(_, v)| v.trim()).unwrap_or(""))
                            .collect();

                        if !status_code.is_empty()
                            && (status_code.starts_with("2") || status_code.starts_with("3"))
                        {
                            let backend_url = format!("https://{}:{}", ip, port);
                            found_services.push(backend_url.clone());

                            // Special handling for UniFi Controller on port 8443
                            if *port == 8443 {
                                // Check if this looks like UniFi (check response headers or content)
                                let is_unifi = https_result.contains("unifi")
                                    || https_result.contains("UniFi")
                                    || final_url.contains("unifi")
                                    || https_result.to_lowercase().contains("unifi");

                                if is_unifi {
                                    // Map to "unify" instead of server name
                                    discovered.insert("unify".to_string(), backend_url.clone());
                                    println!(
                                        "{}",
                                        format!(
                                            "    ✓ UniFi Controller detected on {}:{} → Status: {}",
                                            ip, port, status_code
                                        )
                                        .green()
                                    );
                                    continue; // Skip normal server name mapping
                                }
                            }

                            let name_str = name.to_string();

                            // Check if this is an Unraid server - prefer HTTPS on 443 for Unraid
                            let is_unraid = config
                                .get_server_config(name)
                                .map(|sc| {
                                    matches!(sc.server_type, crate::config::ServerType::Unraid)
                                })
                                .unwrap_or(false);

                            // For Unraid servers, only use HTTPS on port 443, skip other ports
                            if is_unraid && *port != 443 {
                                continue; // Skip non-443 ports for Unraid servers
                            }

                            let should_use_https = if let Some(existing) = discovered.get(&name_str)
                            {
                                if is_unraid && *port == 443 {
                                    // For Unraid, always prefer HTTPS on 443
                                    true
                                } else {
                                    // For other servers, prefer HTTPS unless existing is HTTP on port 80
                                    !existing.contains("http://") || !existing.contains(":80")
                                }
                            } else {
                                true
                            };

                            if should_use_https {
                                discovered.insert(name_str, backend_url.clone());
                            }
                            println!(
                                "{}",
                                format!("    ✓ HTTPS {}:{} → Status: {}", ip, port, status_code)
                                    .green()
                            );
                            if !locations.is_empty() {
                                for (i, loc) in locations.iter().enumerate() {
                                    println!(
                                        "{}",
                                        format!("      Redirect {}: {}", i + 1, loc).cyan()
                                    );
                                }
                            }
                            if !final_url.is_empty()
                                && final_url != format!("https://{}:{}", ip, port)
                            {
                                println!("{}", format!("      Final URL: {}", final_url).cyan());
                            }
                        }
                    }
                }
            }

            if found_services.is_empty() {
                println!(
                    "{}",
                    format!("    ⚠ No accessible web services found on {}", ip).yellow()
                );
            } else {
                println!(
                    "{}",
                    format!(
                        "    Summary: Found {} accessible service(s) on {}",
                        found_services.len(),
                        ip
                    )
                    .green()
                );
                for service in &found_services {
                    println!("{}", format!("      - {}", service).cyan());
                }
            }
        }

        Ok(discovered)
    }

    /// Update Caddyfile with discovered backend addresses
    fn update_caddyfile_backends(
        caddyfile_content: &str,
        discovered_backends: &std::collections::HashMap<String, String>,
        config: &Config,
    ) -> Result<String> {
        let mut updated_lines: Vec<String> = Vec::new();
        let mut in_server_block = false;
        let mut current_server: Option<String> = None;
        let mut in_transport_block = false;
        let mut needs_tls_insecure = false;
        let mut transport_brace_count = 0;
        let mut skip_transport_block = false; // Flag to skip transport block for HTTP backends
        let mut skip_next_closing_brace = false; // Flag to skip closing brace after writing complete block
        let mut skip_next_reverse_proxy_closing_brace = false; // Flag to skip closing brace when removing empty block for HTTP backends
        let mut add_transport_before_close = false; // Flag to add transport block before closing brace for HTTPS backends
        let mut in_reverse_proxy_block = false; // Track if we're inside a reverse_proxy block
        let mut reverse_proxy_brace_count = 0; // Track brace depth for reverse_proxy block
        let mut updated_servers = std::collections::HashSet::new(); // Track which servers have been updated to avoid duplicate messages

        for line in caddyfile_content.lines() {
            let trimmed = line.trim();

            // Check if this line starts a server block (e.g., "willow.{base_domain} {")
            if let Some(server_name) = discovered_backends.keys().find(|name| {
                let domain = format!("{}.{}", name, config.base_domain);
                trimmed.starts_with(&domain) || trimmed.starts_with(&format!("{} {{", domain))
            }) {
                in_server_block = true;
                current_server = Some(server_name.clone());
                in_transport_block = false;
                needs_tls_insecure = false;
                transport_brace_count = 0;
                skip_transport_block = false; // Reset when entering new server block
                skip_next_closing_brace = false; // Reset when entering new server block
                skip_next_reverse_proxy_closing_brace = false; // Reset when entering new server block
                add_transport_before_close = false; // Reset when entering new server block
                in_reverse_proxy_block = false; // Reset when entering new server block
                reverse_proxy_brace_count = 0; // Reset when entering new server block
                updated_lines.push(line.to_string());
                continue;
            }

            // If we're in a server block and find a reverse_proxy line, update it
            if in_server_block {
                if trimmed.starts_with("reverse_proxy") {
                    if let Some(server_name) = &current_server {
                        if let Some(backend_url) = discovered_backends.get(server_name) {
                            // Check if backend URL is HTTPS
                            let is_https = backend_url.starts_with("https://");

                            // Extract any additional config after the URL (e.g., "{ transport http { ... } }")
                            let rest_of_line = if let Some(brace_pos) = trimmed.find('{') {
                                &trimmed[brace_pos..]
                            } else {
                                ""
                            };

                            // If backend is HTTP, we must NOT have a transport block with tls_insecure_skip_verify
                            // If backend is HTTPS, we need the transport block
                            let new_line = if is_https {
                                // HTTPS backend - keep or add transport block
                                // Check if rest_of_line is empty or just an opening brace (empty block)
                                if rest_of_line.is_empty() {
                                    // No block at all - write complete block
                                    format!("    reverse_proxy {} {{\n        transport http {{\n            tls_insecure_skip_verify\n        }}\n    }}", backend_url)
                                } else if rest_of_line.trim() == "{" {
                                    // Just opening brace - there are likely directives on subsequent lines
                                    // Write the opening line and set flag to add transport before closing brace
                                    add_transport_before_close = true;
                                    format!("    reverse_proxy {} {{", backend_url)
                                } else if !rest_of_line.contains("transport") {
                                    // Has other config on same line but no transport - add transport block
                                    // Extract the closing brace and add transport before it
                                    if let Some(closing_pos) = rest_of_line.rfind('}') {
                                        let before_close = &rest_of_line[..closing_pos];
                                        format!("    reverse_proxy {} {}\n        transport http {{\n            tls_insecure_skip_verify\n        }}\n    }}", backend_url, before_close)
                                    } else {
                                        // No closing brace on same line - set flag to add transport before closing brace
                                        add_transport_before_close = true;
                                        format!(
                                            "    reverse_proxy {} {}",
                                            backend_url, rest_of_line
                                        )
                                    }
                                } else {
                                    // Already has transport block - keep as-is
                                    format!("    reverse_proxy {} {}", backend_url, rest_of_line)
                                }
                            } else {
                                // HTTP backend - remove transport block if present
                                if rest_of_line.contains("transport")
                                    && rest_of_line.contains("tls_insecure_skip_verify")
                                {
                                    // Remove the transport block, keep other directives like header_up
                                    // Simple approach: if it only has transport, remove everything
                                    if rest_of_line.trim() == "{"
                                        || rest_of_line.matches("header_up").count() == 0
                                    {
                                        // If it's just an opening brace, we'll need to skip the closing brace
                                        if rest_of_line.trim() == "{" {
                                            skip_next_reverse_proxy_closing_brace = true;
                                        }
                                        format!("    reverse_proxy {}", backend_url)
                                    } else {
                                        // Keep header_up directives, remove transport block
                                        // This is a simplified approach - in practice, we'd need proper parsing
                                        let cleaned = rest_of_line
                                            .lines()
                                            .filter(|line| {
                                                let l = line.trim();
                                                !l.contains("transport")
                                                    && !l.contains("tls_insecure_skip_verify")
                                            })
                                            .collect::<Vec<_>>()
                                            .join("\n");
                                        if cleaned.trim().is_empty()
                                            || cleaned.trim() == "{"
                                            || cleaned.trim() == "}"
                                        {
                                            format!("    reverse_proxy {}", backend_url)
                                        } else {
                                            format!("    reverse_proxy {} {}", backend_url, cleaned)
                                        }
                                    }
                                } else {
                                    // No transport block or no tls_insecure_skip_verify
                                    if rest_of_line.is_empty() {
                                        format!("    reverse_proxy {}", backend_url)
                                    } else if rest_of_line.trim() == "{" {
                                        // Empty block - remove it and skip the closing brace
                                        skip_next_reverse_proxy_closing_brace = true;
                                        format!("    reverse_proxy {}", backend_url)
                                    } else {
                                        format!(
                                            "    reverse_proxy {} {}",
                                            backend_url, rest_of_line
                                        )
                                    }
                                }
                            };

                            // If new_line contains newlines (multi-line block), split it into separate lines
                            if new_line.contains('\n') {
                                let lines: Vec<&str> = new_line.split('\n').collect();
                                for (idx, line) in lines.iter().enumerate() {
                                    updated_lines.push(line.to_string());

                                    // Track reverse_proxy block state for the first line
                                    if idx == 0 {
                                        let is_reverse_proxy_with_brace =
                                            line.contains("reverse_proxy") && line.contains("{");
                                        if is_reverse_proxy_with_brace {
                                            in_reverse_proxy_block = true;
                                            reverse_proxy_brace_count = line.matches('{').count()
                                                - line.matches('}').count();
                                        }
                                    } else {
                                        // Track braces for subsequent lines
                                        if in_reverse_proxy_block {
                                            if line.contains('{') {
                                                reverse_proxy_brace_count +=
                                                    line.matches('{').count();
                                            }
                                            if line.contains('}') {
                                                reverse_proxy_brace_count -=
                                                    line.matches('}').count();
                                            }
                                            // If we've closed all braces, we're done with the block
                                            if reverse_proxy_brace_count == 0 {
                                                in_reverse_proxy_block = false;
                                            }
                                        }
                                    }
                                }
                            } else {
                                // Single line - push as-is
                                let is_reverse_proxy_with_brace =
                                    new_line.contains("reverse_proxy") && new_line.contains("{");
                                let reverse_proxy_braces = if is_reverse_proxy_with_brace {
                                    new_line.matches('{').count() - new_line.matches('}').count()
                                } else {
                                    0
                                };

                                updated_lines.push(new_line);

                                // Track reverse_proxy block state
                                if is_reverse_proxy_with_brace {
                                    in_reverse_proxy_block = true;
                                    reverse_proxy_brace_count = reverse_proxy_braces;
                                }
                            }

                            // Track transport block state for HTTPS backends only
                            if is_https && rest_of_line.contains("transport") {
                                needs_tls_insecure = true;
                                in_transport_block = true;
                                transport_brace_count = rest_of_line.matches('{').count()
                                    - rest_of_line.matches('}').count();
                            } else if !is_https {
                                // HTTP backend - skip any transport block
                                in_transport_block = false;
                                needs_tls_insecure = false;
                                transport_brace_count = 0;
                                skip_transport_block = true; // Skip transport block lines
                            }

                            // Only print update message once per server
                            if !updated_servers.contains(server_name) {
                                println!(
                                    "{}",
                                    format!(
                                        "    Updated {} backend to: {}",
                                        server_name, backend_url
                                    )
                                    .green()
                                );
                                updated_servers.insert(server_name.clone());
                            }
                            continue;
                        }
                    }
                }

                // Track transport block state
                if skip_transport_block {
                    // Skip transport block lines for HTTP backends
                    if trimmed.starts_with("transport") {
                        in_transport_block = true;
                        transport_brace_count =
                            trimmed.matches('{').count() - trimmed.matches('}').count();
                    }
                    if in_transport_block {
                        if trimmed.contains('{') {
                            transport_brace_count += trimmed.matches('{').count();
                        }
                        if trimmed.contains('}') {
                            transport_brace_count -= trimmed.matches('}').count();
                        }
                        if transport_brace_count <= 0 {
                            in_transport_block = false;
                            skip_transport_block = false;
                            transport_brace_count = 0;
                        }
                    }
                    // Skip this line (don't add it to updated_lines)
                    continue;
                } else if in_transport_block {
                    if trimmed.contains('{') {
                        transport_brace_count += trimmed.matches('{').count();
                    }
                    if trimmed.contains('}') {
                        transport_brace_count -= trimmed.matches('}').count();
                    }

                    // If we're in a transport block and need tls_insecure_skip_verify, add it before the closing brace
                    if needs_tls_insecure && transport_brace_count == 1 && trimmed == "}" {
                        updated_lines.push("            tls_insecure_skip_verify".to_string());
                        needs_tls_insecure = false;
                    }

                    if transport_brace_count <= 0 {
                        in_transport_block = false;
                        needs_tls_insecure = false;
                        transport_brace_count = 0;
                    }
                } else if trimmed.starts_with("transport") {
                    in_transport_block = true;
                    transport_brace_count =
                        trimmed.matches('{').count() - trimmed.matches('}').count();
                    // If we find a transport block, we don't need to add one
                    if add_transport_before_close {
                        add_transport_before_close = false;
                    }
                    // Check if we need tls_insecure_skip_verify based on the backend URL
                    if let Some(server_name) = &current_server {
                        if let Some(backend_url) = discovered_backends.get(server_name) {
                            if backend_url.starts_with("https://") {
                                needs_tls_insecure = true;
                            }
                        }
                    }
                }

                // Track reverse_proxy block braces
                if in_reverse_proxy_block {
                    if trimmed.contains('{') {
                        reverse_proxy_brace_count += trimmed.matches('{').count();
                    }
                    if trimmed.contains('}') {
                        reverse_proxy_brace_count -= trimmed.matches('}').count();
                    }

                    // If we're closing the reverse_proxy block and need to skip it (empty block removed)
                    if trimmed == "}"
                        && reverse_proxy_brace_count == 0
                        && skip_next_reverse_proxy_closing_brace
                    {
                        skip_next_reverse_proxy_closing_brace = false;
                        in_reverse_proxy_block = false;
                        reverse_proxy_brace_count = 0;
                        continue; // Skip the closing brace
                    }

                    // If we're closing the reverse_proxy block and need to add transport
                    if trimmed == "}"
                        && reverse_proxy_brace_count == 0
                        && add_transport_before_close
                    {
                        // Add transport block before closing the reverse_proxy block
                        updated_lines.push("        transport http {".to_string());
                        updated_lines.push("            tls_insecure_skip_verify".to_string());
                        updated_lines.push("        }".to_string());
                        // Add the closing brace for reverse_proxy block (replacing the original)
                        updated_lines.push("    }".to_string());
                        add_transport_before_close = false;
                        in_reverse_proxy_block = false;
                        reverse_proxy_brace_count = 0;
                        continue; // Skip the original closing brace
                    }

                    if reverse_proxy_brace_count <= 0 {
                        in_reverse_proxy_block = false;
                        reverse_proxy_brace_count = 0;
                    }
                }

                // Check if we're leaving the server block (closing brace on its own line)
                if trimmed == "}"
                    && in_server_block
                    && !in_transport_block
                    && !skip_transport_block
                    && !in_reverse_proxy_block
                {
                    // Skip this closing brace if we just wrote a complete block
                    if skip_next_closing_brace {
                        skip_next_closing_brace = false;
                        continue; // Skip this line
                    }
                    in_server_block = false;
                    current_server = None;
                    skip_transport_block = false; // Reset flag when leaving server block
                }
            }

            // Keep the original line
            updated_lines.push(line.to_string());
        }

        Ok(updated_lines.join("\n"))
    }

    /// Test connectivity to backend services from Caddy container
    async fn test_backend_connectivity(ssh: &SshClient, config: &Config) -> Result<()> {
        println!(
            "{}",
            "Testing backend service connectivity from Caddy container...".yellow()
        );

        // Determine Caddyfile path dynamically (Unraid vs Debian)
        let unraid_path = "/mnt/user/appdata/caddy/Caddyfile";
        let debian_path = "/opt/caddy/Caddyfile";
        let check_unraid = format!("test -f {} && echo 'unraid' || echo 'debian'", unraid_path);
        let path_check = ssh.execute(&check_unraid)?;
        let path_result_str = String::from_utf8_lossy(&path_check.stdout);
        let path_result = path_result_str.trim();
        let caddyfile_path = if path_result == "unraid" {
            unraid_path
        } else {
            debian_path
        };

        // Read the entire Caddyfile and parse it properly to match domains with backends
        let read_cmd = format!("cat {}", caddyfile_path);
        let caddyfile_output = ssh.execute(&read_cmd)?;

        if !caddyfile_output.status.success() {
            println!(
                "{}",
                format!(
                    "  ⚠ Could not read Caddyfile at {} for connectivity testing",
                    caddyfile_path
                )
                .yellow()
            );
            return Ok(());
        }

        let caddyfile_content = String::from_utf8_lossy(&caddyfile_output.stdout);
        let mut domain_backend_pairs = Vec::new();
        let mut current_domain: Option<String> = None;

        // Parse the Caddyfile to match domains with their backends
        for line in caddyfile_content.lines() {
            let trimmed = line.trim();

            // Check if this is a domain line (e.g., "willow.scottkey.me {")
            if trimmed.contains(&config.base_domain) && !trimmed.starts_with('#') {
                if let Some(domain) = trimmed.split_whitespace().next() {
                    if domain.ends_with(&config.base_domain) {
                        current_domain = Some(domain.to_string());
                    }
                }
            }

            // Check if this is a reverse_proxy line
            if let Some(domain) = &current_domain {
                if trimmed.starts_with("reverse_proxy") && !trimmed.contains("localhost") {
                    // Extract the backend URL (handle both simple and with transport config)
                    let backend = trimmed
                        .replace("reverse_proxy", "")
                        .trim()
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_string();

                    if !backend.is_empty()
                        && (backend.starts_with("http://") || backend.starts_with("https://"))
                    {
                        domain_backend_pairs.push((domain.clone(), backend));
                    }
                }
            }

            // Reset domain when we hit a closing brace
            if trimmed == "}" {
                current_domain = None;
            }
        }

        if domain_backend_pairs.is_empty() {
            println!(
                "{}",
                "  ⚠ No domain-backend pairs found in Caddyfile".yellow()
            );
            return Ok(());
        }

        let mut test_count = 0;
        let mut success_count = 0;

        for (domain, backend) in &domain_backend_pairs {
            test_count += 1;

            // Extract IP and port from backend URL
            let (ip, port, is_https) = if let Some(addr) = backend
                .strip_prefix("http://")
                .or_else(|| backend.strip_prefix("https://"))
            {
                let https = backend.starts_with("https://");
                if let Some((host, port_str)) = addr.split_once(':') {
                    (host, port_str, https)
                } else {
                    (addr, if https { "443" } else { "80" }, https)
                }
            } else {
                println!(
                    "{}",
                    format!("  ⚠ Skipping {} - invalid backend URL: {}", domain, backend).yellow()
                );
                continue;
            };

            println!("{}", format!("  Testing {} → {}", domain, backend).cyan());

            // Test TCP connectivity first (nc should be available in alpine)
            let tcp_test = format!(
                "docker exec caddy sh -c 'timeout 3 nc -zv {} {} 2>&1 || echo \"TCP_FAILED\"'",
                ip, port
            );
            let tcp_output = ssh.execute(&tcp_test)?;
            let tcp_result = String::from_utf8_lossy(&tcp_output.stdout);

            if tcp_result.contains("TCP_FAILED")
                || (tcp_result.contains("punt!")
                    && !tcp_result.contains("succeeded")
                    && !tcp_result.contains("open"))
            {
                println!(
                    "{}",
                    format!("    ⚠ TCP connection to {}:{} failed", ip, port).yellow()
                );
                if !tcp_result.contains("TCP_FAILED") {
                    println!(
                        "{}",
                        format!("      Output: {}", tcp_result.trim()).yellow()
                    );
                }
                // Still try HTTP test even if TCP test is ambiguous
            }

            // Test HTTP/HTTPS connectivity using wget (more likely to be available than curl)
            // If wget isn't available, we'll just report TCP status
            let protocol = if is_https { "https" } else { "http" };
            let http_test = format!(
                "docker exec caddy sh -c 'timeout 5 wget --spider --no-check-certificate -q -O /dev/null {}://{}:{} 2>&1 && echo \"HTTP_OK\" || echo \"HTTP_FAILED\"'",
                protocol, ip, port
            );
            let http_output = ssh.execute(&http_test)?;
            let http_result = String::from_utf8_lossy(&http_output.stdout)
                .trim()
                .to_string();

            if http_result.contains("HTTP_OK") {
                println!(
                    "{}",
                    format!("    ✓ {} → {} (HTTP reachable)", domain, backend).green()
                );
                success_count += 1;
            } else if http_result.contains("HTTP_FAILED") {
                // If wget failed but TCP succeeded, the service might be up but not HTTP
                if tcp_result.contains("succeeded") || tcp_result.contains("open") {
                    println!(
                        "{}",
                        format!(
                            "    ⚠ {} → {} - TCP open but HTTP not responding",
                            domain, backend
                        )
                        .yellow()
                    );
                } else {
                    println!(
                        "{}",
                        format!("    ⚠ {} → {} - Not reachable", domain, backend).yellow()
                    );
                }
            } else {
                // wget might not be available, fall back to TCP test result
                if tcp_result.contains("succeeded") || tcp_result.contains("open") {
                    println!(
                        "{}",
                        format!("    ✓ {} → {} (TCP reachable)", domain, backend).green()
                    );
                    success_count += 1;
                } else {
                    println!(
                        "{}",
                        format!("    ⚠ {} → {} - Not reachable", domain, backend).yellow()
                    );
                }
            }
        }

        println!(
            "{}",
            format!(
                "  Connectivity test complete: {}/{} backends reachable",
                success_count, test_count
            )
            .cyan()
        );

        Ok(())
    }

    /// Setup DNS for Caddy via AdGuard Home
    async fn setup_caddy_dns(
        config: &Config,
        _caddy_server: &str,
        dns_ip: &str,
        _target_host: &str,
        domains: Option<&[String]>,
    ) -> Result<()> {
        println!("{}", "Configuring DNS for Caddy...".yellow());

        let adguard_config = &config.adguard_config;

        let (adguard_host, adguard_username, adguard_password) =
            if let (Some(host), Some(user), Some(pass)) = (
                adguard_config.host.as_ref(),
                adguard_config.username.as_ref(),
                adguard_config.password.as_ref(),
            ) {
                (Some(host.clone()), Some(user.clone()), Some(pass.clone()))
            } else if adguard_config.auto_detect {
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

            let mut server_ips = std::collections::HashMap::new();
            server_ips.insert("caddy".to_string(), dns_ip.to_string());

            for server in &config.servers {
                if let Some(server_ip) = config.get_local_ip(server) {
                    server_ips.insert(server.clone(), server_ip);
                }
            }

            match crate::services::adguard::AdGuardService::set_adguard_dns_via_api(
                &host,
                &user,
                &pass,
                config,
                &server_ips,
                domains,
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
                        format!("  caddy.{} → {}", config.base_domain, dns_ip).cyan()
                    );
                }
                Err(e) => {
                    println!(
                        "{}",
                        format!("  ⚠ Failed to configure AdGuard Home DNS: {}", e).yellow()
                    );
                    println!(
                        "{}",
                        format!("  Manual DNS: caddy.{} → {}", config.base_domain, dns_ip).cyan()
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
                format!("  Manual DNS: caddy.{} → {}", config.base_domain, dns_ip).cyan()
            );
        }

        Ok(())
    }

    /// List all configured services from the Caddyfile
    async fn list_configured_services(ssh: &SshClient, config: &Config) -> Result<()> {
        // Determine Caddyfile path based on server type (check if Unraid path exists, otherwise use Debian path)
        let unraid_path = "/mnt/user/appdata/caddy/Caddyfile";
        let debian_path = "/opt/caddy/Caddyfile";
        let check_unraid = format!("test -f {} && echo 'unraid' || echo 'debian'", unraid_path);
        let path_check = ssh.execute(&check_unraid)?;
        let path_result_str = String::from_utf8_lossy(&path_check.stdout);
        let path_result = path_result_str.trim();
        let caddyfile_path = if path_result == "unraid" {
            unraid_path
        } else {
            debian_path
        };

        // Extract domain names from Caddyfile
        // Pattern: lines that start with a domain name (may have leading whitespace or comments)
        // Match: domain.{base_domain} { or # domain.{base_domain}
        let escaped_domain = config.base_domain.replace(".", "\\.");
        let extract_domains = format!(
            "grep -E '^[[:space:]]*[a-zA-Z0-9.-]+\\.{}\\b' {} 2>/dev/null | grep -v '^[[:space:]]*#' | sed 's/{{.*//' | sed 's/#.*//' | sed 's/^[[:space:]]*//' | sed 's/[[:space:]]*$//' | sort -u || true",
            escaped_domain,
            caddyfile_path
        );

        let domains_output = ssh.execute(&extract_domains)?;
        if domains_output.status.success() {
            let domains = String::from_utf8_lossy(&domains_output.stdout);
            let domain_list: Vec<&str> = domains
                .lines()
                .filter(|line| {
                    let trimmed = line.trim();
                    !trimmed.is_empty()
                        && trimmed.contains(&config.base_domain)
                        && !trimmed.starts_with('#')
                })
                .collect();

            if !domain_list.is_empty() {
                for domain in &domain_list {
                    let domain_clean = domain.trim();
                    if !domain_clean.is_empty() {
                        println!("{}", format!("    - https://{}", domain_clean).green());
                    }
                }
            } else {
                // Fallback: try simpler pattern
                let simple_extract = format!(
                    "grep -oE '[a-zA-Z0-9.-]+\\.{}\\b' {} 2>/dev/null | grep -v '^#' | sort -u || true",
                    escaped_domain,
                    caddyfile_path
                );
                let simple_output = ssh.execute(&simple_extract)?;
                if simple_output.status.success() {
                    let domains = String::from_utf8_lossy(&simple_output.stdout);
                    let domain_list: Vec<&str> = domains
                        .lines()
                        .filter(|line| !line.trim().is_empty())
                        .collect();

                    if !domain_list.is_empty() {
                        for domain in &domain_list {
                            println!("{}", format!("    - https://{}", domain.trim()).green());
                        }
                    } else {
                        println!("{}", "    (No services found in Caddyfile)".yellow());
                    }
                } else {
                    println!("{}", "    (Could not read Caddyfile)".yellow());
                }
            }
        } else {
            println!("{}", "    (Could not read Caddyfile)".yellow());
        }

        Ok(())
    }

    /// Extract domain names from Caddyfile content
    fn extract_domains_from_caddyfile(
        caddyfile_content: &str,
        config: &Config,
    ) -> Result<Vec<String>> {
        let mut domains = Vec::new();

        // Pattern to match domain names: domain.{base_domain} {
        // This regex matches lines that start with a domain (possibly with leading whitespace)
        // and are not commented out
        let domain_pattern = format!(
            r"(?m)^\s*([a-zA-Z0-9.-]+\.{})\s*\{{",
            config.base_domain.replace(".", r"\.")
        );
        let re = Regex::new(&domain_pattern).context("Failed to compile domain regex")?;

        for line in caddyfile_content.lines() {
            let trimmed = line.trim();
            // Skip comments and empty lines
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            // Check if this line matches our pattern
            if let Some(captures) = re.captures(line) {
                if let Some(domain) = captures.get(1) {
                    let domain_str = domain.as_str().to_string();
                    // Only add if it's not already in the list
                    if !domains.contains(&domain_str) {
                        domains.push(domain_str);
                    }
                }
            }
        }

        Ok(domains)
    }

    /// Fallback to HTTP-01 challenge by removing DNS-01 challenges from Caddyfile
    async fn fallback_to_http01_challenge(ssh: &SshClient, _config: &Config) -> Result<()> {
        // Determine Caddyfile path
        let unraid_path = "/mnt/user/appdata/caddy/Caddyfile";
        let debian_path = "/opt/caddy/Caddyfile";
        let check_unraid = format!("test -f {} && echo 'unraid' || echo 'debian'", unraid_path);
        let path_check = ssh.execute(&check_unraid)?;
        let path_result_str = String::from_utf8_lossy(&path_check.stdout);
        let path_result = path_result_str.trim();
        let caddyfile_path = if path_result == "unraid" {
            unraid_path
        } else {
            debian_path
        };

        // Read current Caddyfile
        let read_cmd = format!("cat {}", caddyfile_path);
        let caddyfile_output = ssh.execute(&read_cmd)?;
        if !caddyfile_output.status.success() {
            anyhow::bail!("Could not read Caddyfile at {}", caddyfile_path);
        }

        let mut caddyfile_content = String::from_utf8_lossy(&caddyfile_output.stdout).to_string();

        // Remove DNS-01 challenge blocks (tls { dns cloudflare ... })
        // Match patterns like:
        //     tls {
        //         dns cloudflare {env.CF_DNS_API_TOKEN}
        //     }
        let dns_challenge_pattern =
            regex::Regex::new(r"(?m)^\s*tls\s*\{\s*\n\s*dns\s+cloudflare\s+.*?\n\s*\}\s*$")?;
        caddyfile_content = dns_challenge_pattern
            .replace_all(&caddyfile_content, "")
            .to_string();

        // Also handle single-line format: tls { dns cloudflare {env.CF_DNS_API_TOKEN} }
        let dns_challenge_single_line =
            regex::Regex::new(r"(?m)^\s*tls\s*\{\s*dns\s+cloudflare\s+.*?\s*\}\s*$")?;
        caddyfile_content = dns_challenge_single_line
            .replace_all(&caddyfile_content, "")
            .to_string();

        // Clean up any empty tls blocks
        let empty_tls_pattern = regex::Regex::new(r"(?m)^\s*tls\s*\{\s*\}\s*$")?;
        caddyfile_content = empty_tls_pattern
            .replace_all(&caddyfile_content, "")
            .to_string();

        // Write updated Caddyfile back
        let temp_file = format!("/tmp/caddyfile_fallback_{}", std::process::id());
        let write_cmd = format!(
            "cat > {} << 'KEPLER_EOF'\n{}\nKEPLER_EOF",
            temp_file, caddyfile_content
        );
        ssh.execute_success(&write_cmd)?;

        // Copy to actual location with proper permissions
        let copy_cmd = format!(
            "sudo cp {} {} && sudo chmod 644 {}",
            temp_file, caddyfile_path, caddyfile_path
        );
        ssh.execute_success(&copy_cmd)?;

        // Clean up temp file
        let _ = ssh.execute(&format!("rm -f {}", temp_file));

        Ok(())
    }
}

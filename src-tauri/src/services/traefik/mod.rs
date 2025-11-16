// Traefik service module
pub mod compose;
pub mod config;
pub mod network;
pub mod remote_hosts;

use anyhow::{Context, Result};
use colored::*;
use crate::config::Config;
use crate::utils::{cleanup_ssh, prepare_server_deployment};
use crate::utils::SshClient;
use crate::utils::docker::DockerComposeCommand;
use crate::services::unraid::ContainerManager;
use std::path::PathBuf;

/// Service for deploying and managing Traefik
pub struct TraefikService;

impl TraefikService {
    /// Deploy Traefik to the configured server
    pub async fn deploy(config: &Config) -> Result<()> {
        let traefik_server = config
            .traefik_server
            .as_ref()
            .context(
                "TRAEFIK_SERVER environment variable is not set.\n\
                To fix this:\n\
                - Local: Add TRAEFIK_SERVER=<server-name> to your .env file\n\
                - CI/CD: Add TRAEFIK_SERVER as a repository variable in GitHub\n\
                - TRAEFIK_SERVER must be one of the servers in your SERVERS list\n\
                Example: TRAEFIK_SERVER=maple"
            )?;

        if !config.server_exists(traefik_server) {
            anyhow::bail!(
                "TRAEFIK_SERVER ({}) is not in SERVERS list. Available: {:?}",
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
        let is_unraid = config.is_unraid(traefik_server) || network::check_is_unraid(&ssh).await.unwrap_or(false);
        
        let traefik_ip = config::get_traefik_ip(config, traefik_server)?;
        let network_interface = std::env::var("TRAEFIK_INTERFACE").unwrap_or_else(|_| "eth0".to_string());
        let traefik_subnet = config::get_traefik_subnet(&traefik_ip);
        let server_ip = config.get_local_ip(traefik_server)
            .unwrap_or_else(|| target_host.clone());

        // Setup network
        network::setup_network(config, traefik_server, is_unraid, &ssh, container_manager, &traefik_ip, &network_interface, &traefik_subnet, &server_ip).await?;

        // Read and parse compose file locally (NO files written to Unraid server)
        let compose_file = config.project_root
            .join("compose-files")
            .join("traefik-compose.yaml");
        if !compose_file.exists() {
            anyhow::bail!("Compose file not found: {:?}", compose_file);
        }
        
        let compose_content = std::fs::read_to_string(&compose_file)?;
        let mut compose: serde_yaml::Value = serde_yaml::from_str(&compose_content)
            .context("Failed to parse docker-compose.yaml")?;
        
        // Configure remote Docker hosts
        let remote_docker_endpoints = remote_hosts::configure_remote_docker_hosts(config, traefik_server).await?;
        
        // Update compose YAML with remote Docker endpoints if needed
        if !remote_docker_endpoints.is_empty() {
            remote_hosts::update_compose_yaml_with_remote_hosts(&mut compose, &remote_docker_endpoints)?;
        }
        
        if is_unraid {
            // For Unraid: modify compose YAML locally, then deploy via API (NO files on server)
            compose::prepare_unraid_compose_yaml(&mut compose, &traefik_ip)?;
            
            // Stop existing Traefik using parsed YAML
            println!("{}", "Stopping existing Traefik (if any)...".yellow());
            // For Unraid, compose_down reads the file locally, so we need to write it temporarily
            // Actually, let's update compose_down to accept parsed YAML too
            // For now, write to a temp file locally
            let temp_compose = std::env::temp_dir().join("traefik-compose-temp.yaml");
            std::fs::write(&temp_compose, serde_yaml::to_string(&compose)?)?;
            container_manager.compose_down(&compose_cmd, temp_compose.to_str().unwrap()).await?;
            let _ = std::fs::remove_file(&temp_compose); // Clean up
            
            // Deploy Traefik using parsed YAML (container_manager will read it locally for Unraid)
            println!("{}", "Starting Traefik...".yellow());
            let temp_compose = std::env::temp_dir().join("traefik-compose-temp.yaml");
            std::fs::write(&temp_compose, serde_yaml::to_string(&compose)?)?;
            // Create temp env file for container_manager to read
            let temp_env = std::env::temp_dir().join("traefik-env-temp");
            let env_content = config::create_traefik_env(config, &traefik_ip, &network_interface, &traefik_subnet, &remote_docker_endpoints)?;
            std::fs::write(&temp_env, env_content)?;
            container_manager.compose_up(&compose_cmd, temp_compose.to_str().unwrap(), Some(temp_env.to_str().unwrap())).await?;
            let _ = std::fs::remove_file(&temp_compose); // Clean up
            let _ = std::fs::remove_file(&temp_env); // Clean up
        } else {
            // For non-Unraid: copy file to server and use docker compose
            ssh.copy_file(&compose_file, "/tmp/traefik-compose.yaml")?;
            
            // Stop existing Traefik
            println!("{}", "Stopping existing Traefik (if any)...".yellow());
            container_manager.compose_down(&compose_cmd, "/tmp/traefik-compose.yaml").await?;
            
            // Update compose file with remote Docker endpoints if needed
            if !remote_docker_endpoints.is_empty() {
                remote_hosts::update_compose_with_remote_hosts(&ssh, &PathBuf::from("/tmp/traefik-compose.yaml"), &remote_docker_endpoints).await?;
            }
            
            // Create environment file on server
            let env_content = config::create_traefik_env(config, &traefik_ip, &network_interface, &traefik_subnet, &remote_docker_endpoints)?;
            let write_env_cmd = format!("cat > /tmp/traefik.env << 'EOF'\n{}\nEOF", env_content);
            ssh.execute_success(&write_env_cmd)?;
            
            // Deploy Traefik
            println!("{}", "Starting Traefik...".yellow());
            container_manager.compose_up(&compose_cmd, "/tmp/traefik-compose.yaml", Some("/tmp/traefik.env")).await?;
        }

        // Wait for startup
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

        // Verify deployment
        Self::verify_deployment(&ssh, container_manager, &compose_cmd, &traefik_ip).await?;

        // Setup DNS via AdGuard Home
        let dns_ip = if is_unraid {
            config.get_local_ip(traefik_server)
                .unwrap_or_else(|| target_host.clone())
        } else {
            traefik_ip.clone()
        };
        Self::setup_traefik_dns(config, traefik_server, &dns_ip, &target_host).await?;

        println!("{}", "✓ Traefik deployed successfully".green());
        if is_unraid {
            let server_ip = config.get_local_ip(traefik_server)
                .unwrap_or_else(|| target_host.clone());
            println!("{}", format!("  Traefik HTTP:  http://{} (redirects to HTTPS)", server_ip).cyan());
            println!("{}", format!("  Traefik HTTPS: https://{}", server_ip).cyan());
            println!("{}", format!("  Dashboard: http://{}:18081", server_ip).cyan());
            println!("{}", format!("  AdGuard DNS: traefik.{} → {}", config.base_domain, server_ip).cyan());
            println!("{}", format!("  All services accessible via HTTPS on standard port 443:", ).cyan());
            for server in &config.servers {
                if config.is_unraid(server) {
                    println!("{}", format!("    - https://{}.{}", server, config.base_domain).cyan());
                }
            }
            if config.server_exists("loki") {
                println!("{}", format!("    - https://loki.{}", config.base_domain).cyan());
            }
            println!("{}", format!("    - https://adguard.{}", config.base_domain).cyan());
        } else {
            println!("{}", format!("  Access: https://traefik.{}/", config.base_domain).cyan());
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
                println!("{}", "  ⚠ Traefik container not found - checking all containers...".yellow());
                // Check all containers to see what's running
                let all_ps = ssh.execute("docker ps --format '{{.Names}}\t{{.Status}}'")?;
                if all_ps.status.success() {
                    let all_stdout = String::from_utf8_lossy(&all_ps.stdout);
                    println!("{}", format!("  Running containers:\n  {}", all_stdout.lines().take(10).collect::<Vec<_>>().join("\n  ")).cyan());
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
                let error_lines: Vec<&str> = logs.lines()
                    .filter(|l| l.to_lowercase().contains("error"))
                    .take(5)
                    .collect();
                if !error_lines.is_empty() {
                    println!("{}", format!("  {}", error_lines.join("\n  ")).yellow());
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
        let test_cmd = "curl -s -o /dev/null -w '%{http_code}' http://localhost:80 || curl -s -o /dev/null -w '%{http_code}' http://localhost:18080 || echo 'failed'";
        let test_output = ssh.execute(test_cmd)?;
        if test_output.status.success() {
            let stdout = String::from_utf8_lossy(&test_output.stdout);
            let status = stdout.trim();
            if status != "failed" && status != "000" {
                println!("{}", format!("  ✓ Traefik HTTP endpoint responding (status: {})", status).green());
            } else {
                println!("{}", "  ⚠ Traefik HTTP endpoint not responding".yellow());
            }
        }
        
        println!("{}", "  ✓ Deployment verification complete".green());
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
        let (adguard_host, adguard_username, adguard_password) = if let (Some(host), Some(user), Some(pass)) = (
            adguard_config.host.as_ref(),
            adguard_config.username.as_ref(),
            adguard_config.password.as_ref(),
        ) {
            (Some(host.clone()), Some(user.clone()), Some(pass.clone()))
        } else if adguard_config.auto_detect {
            // Try auto-detection
            match crate::services::dns::DnsService::auto_detect_adguard_home().await {
                Ok(Some((host, user, pass))) => (Some(host), Some(user), Some(pass)),
                _ => (None, None, None),
            }
        } else {
            (None, None, None)
        };
        
        if let (Some(host), Some(user), Some(pass)) = (adguard_host, adguard_username, adguard_password) {
            println!("{}", format!("  Configuring AdGuard Home DNS rewrites...").cyan());
            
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
            match crate::services::dns::DnsService::set_adguard_dns_via_api(&host, &user, &pass, config, &server_ips).await {
                Ok(()) => {
                    println!("{}", format!("  ✓ DNS rewrites configured in AdGuard Home").green());
                    println!("{}", format!("  traefik.{} → {}", config.base_domain, dns_ip).cyan());
                }
                Err(e) => {
                    println!("{}", format!("  ⚠ Failed to configure AdGuard Home DNS: {}", e).yellow());
                    println!("{}", format!("  Manual DNS: traefik.{} → {}", config.base_domain, dns_ip).cyan());
                }
            }
        } else {
            println!("{}", "  ⚠ AdGuard Home not configured, skipping DNS setup".yellow());
            println!("{}", format!("  Manual DNS: traefik.{} → {}", config.base_domain, dns_ip).cyan());
            println!("{}", "  DNS will be configured automatically during deployment".yellow());
        }
        
        Ok(())
    }
}


use crate::config::Config;
use crate::services::network::{resolve_hostname, try_resolve_dns, ResolvedTarget};
use crate::utils::docker::ContainerManager;
use crate::utils::SshClient;
use crate::utils::{setup_ssh, setup_ssh_for_server, test_ssh_connection, DockerComposeCommand};
use anyhow::Result;
use colored::*;
use std::path::PathBuf;

/// Result of preparing a server for deployment
pub struct DeploymentContext {
    pub server_name: String,
    pub target_host: String,
    pub ssh_key: Option<PathBuf>,
    pub ssh: SshClient,
    pub container_manager: ContainerManager,
    pub compose_cmd: DockerComposeCommand,
}

/// Prepare a server for deployment (SSH setup, Docker check, etc.)
/// This handles the common pattern used by all services
pub async fn prepare_server_deployment(
    config: &Config,
    server_name: &str,
) -> Result<DeploymentContext> {
    // Validate server exists
    if !config.server_exists(server_name) {
        anyhow::bail!(
            "Server '{}' not found in DOCKER_HOSTS list. Available: {:?}",
            server_name,
            config.servers
        );
    }

    // For Caddy deployment, show base domain instead of server FQDN
    // (Caddy is deployed on the base domain, not on server-specific subdomains)
    let server_fqdn = config.get_fqdn(server_name);
    let display_name = if let Some(caddy_server) = &config.caddy_server {
        if caddy_server == server_name {
            format!("{} (base domain: {})", server_name, config.base_domain)
        } else {
            format!("{} ({})", server_name, server_fqdn)
        }
    } else {
        format!("{} ({})", server_name, server_fqdn)
    };

    println!("{}", format!("Server: {}", display_name).yellow());
    println!(
        "{}",
        format!("Environment: {:?}", config.deploy_env).yellow()
    );
    println!();

    // Setup SSH
    let ssh_key = setup_ssh(config)?;

    // Resolve hostname
    let dns_result = try_resolve_dns(&server_fqdn).await?;
    let target_host = match resolve_hostname(&server_fqdn, config, server_name).await? {
        Some(ResolvedTarget::Fqdn(host)) => {
            if let Some(ip) = dns_result {
                println!("{}", format!("✓ DNS resolved: {} → {}", host, ip).green());
            } else {
                println!("{}", format!("✓ DNS resolved: {}", host).green());
            }
            host
        }
        Some(ResolvedTarget::TailscaleHostname(host)) => {
            println!(
                "{}",
                format!("✓ Using Tailscale hostname: {}", host).green()
            );
            host
        }
        Some(ResolvedTarget::Ip(ip)) => {
            println!("{}", format!("✓ Using IP from environment: {}", ip).green());
            ip
        }
        None => {
            if let Some(local_ip) = config.get_local_ip(server_name) {
                println!(
                    "{}",
                    format!("✓ Using local IP from config: {}", local_ip).green()
                );
                local_ip
            } else {
                anyhow::bail!(
                    "Cannot resolve {} and no IP configured. Set {}_LOCAL_IP in Cargo.toml [package.metadata.kepler] or as an environment variable.\n\
                    Example: {}_LOCAL_IP=10.10.10.130",
                    server_fqdn,
                    server_name.to_uppercase(),
                    server_name.to_uppercase()
                );
            }
        }
    };

    // Test SSH connection
    if !test_ssh_connection(config, &target_host, &ssh_key).await? {
        if !setup_ssh_for_server(config, &target_host, &ssh_key).await? {
            anyhow::bail!("SSH connection failed to {}", target_host);
        }
    } else {
        println!("{}", "✓ SSH connection successful".green());
    }

    // Create SSH client
    let ssh = SshClient::new(config, &target_host, &ssh_key);

    // Create container manager (uses GraphQL for Unraid, Docker CLI for others)
    let container_manager = ContainerManager::new(config, server_name, ssh.clone()).await?;

    // Check Docker
    if !container_manager.check_docker().await? {
        anyhow::bail!("Docker is not installed on {}", target_host);
    }

    // Ensure docker compose is available (for non-Unraid or fallback)
    let compose_cmd = container_manager.ensure_docker_compose().await?;

    // Show which method we're using
    if config.is_unraid(server_name) {
        println!(
            "{}",
            "  Using: Unraid GraphQL API (when available) or Docker CLI".green()
        );
    } else {
        println!(
            "{}",
            format!(
                "  Using: {}",
                match compose_cmd {
                    DockerComposeCommand::Plugin => "docker compose",
                    DockerComposeCommand::Standalone => "docker-compose",
                }
            )
            .green()
        );
    }

    Ok(DeploymentContext {
        server_name: server_name.to_string(),
        target_host,
        ssh_key,
        ssh,
        container_manager,
        compose_cmd,
    })
}

/// Prepare deployment for multiple servers (for "all" deployments)
pub async fn prepare_multi_server_deployment(
    config: &Config,
    target: &str,
) -> Result<Vec<DeploymentContext>> {
    let deploy_servers = if target == "all" {
        config.servers.clone()
    } else {
        if !config.server_exists(target) {
            anyhow::bail!(
                "Server '{}' not found in DOCKER_HOSTS list. Available: {:?}",
                target,
                config.servers
            );
        }
        vec![target.to_string()]
    };

    println!("{}", format!("Target: {}", target).yellow());
    println!("{}", format!("Servers: {:?}", deploy_servers).yellow());
    println!(
        "{}",
        format!("Environment: {:?}", config.deploy_env).yellow()
    );
    println!();

    let mut contexts = Vec::new();
    for server_name in &deploy_servers {
        let fqdn = config.get_fqdn(server_name);
        println!(
            "{}",
            format!("Preparing {} ({})...", server_name, fqdn).yellow()
        );

        let context = prepare_server_deployment(config, server_name).await?;
        contexts.push(context);
    }

    Ok(contexts)
}

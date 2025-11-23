// Install command handler - installs services or provisions servers
use crate::config::Config;
use crate::services::provision_vm;
use crate::services::{CaddyService, PortainerService};
use crate::utils::build_kepler;
use crate::utils::logger::{info_msg, print_info, print_success, print_warning};
use crate::utils::prepare_server_deployment;
use anyhow::{Context, Result};
use tracing::{info, warn};

/// Check if a server is already provisioned (has Docker)
async fn is_server_provisioned(config: &Config, server_name: &str) -> Result<bool> {
    if !config.server_exists(server_name) {
        return Ok(false);
    }

    // Add timeout to prevent hanging on SSH connection
    use tokio::time::{timeout, Duration};

    info!(target: "kepler", server = %server_name, "Checking if server is provisioned");

    let check_result = timeout(
        Duration::from_secs(30), // 30 second timeout for SSH connection
        prepare_server_deployment(config, server_name),
    )
    .await;

    let ctx = match check_result {
        Ok(Ok(ctx)) => ctx,
        Ok(Err(e)) => {
            warn!(target: "kepler", server = %server_name, error = %e, "Failed to connect to server, assuming not provisioned");
            return Ok(false); // Can't connect, assume not provisioned
        }
        Err(_) => {
            warn!(target: "kepler", server = %server_name, "Connection check timed out, assuming not provisioned");
            return Ok(false); // Timeout, assume not provisioned
        }
    };

    // Check if Docker is installed with timeout
    let docker_check = timeout(
        Duration::from_secs(10),
        tokio::task::spawn_blocking({
            let ssh = ctx.ssh.clone();
            move || ssh.execute("command -v docker >/dev/null 2>&1")
        }),
    )
    .await;

    match docker_check {
        Ok(Ok(Ok(output))) => Ok(output.status.success()),
        _ => {
            warn!(target: "kepler", server = %server_name, "Docker check failed or timed out, assuming not provisioned");
            Ok(false)
        }
    }
}

/// Check if a service is already installed
async fn is_service_installed(
    config: &Config,
    service: &str,
    server: Option<&str>,
) -> Result<bool> {
    let server_name = match service {
        "caddy" => server.or_else(|| config.caddy_server.as_deref()),
        "portainer" => server.or_else(|| config.portainer_host.as_deref()),
        _ => server,
    };

    let Some(server_name) = server_name else {
        return Ok(false);
    };

    if !config.server_exists(server_name) {
        return Ok(false);
    }

    let ctx = prepare_server_deployment(config, server_name).await?;

    match service.to_lowercase().as_str() {
        "caddy" => {
            let check = ctx
                .ssh
                .execute("docker ps --filter name=caddy --format '{{.Names}}'")?;
            let output = String::from_utf8_lossy(&check.stdout);
            Ok(output.trim() == "caddy")
        }
        "portainer" => {
            let check = ctx
                .ssh
                .execute("docker ps --filter name=portainer --format '{{.Names}}'")?;
            let output = String::from_utf8_lossy(&check.stdout);
            Ok(output.trim() == "portainer")
        }
        "kepler" => {
            // Check if kepler stack exists in Portainer
            // For now, assume not installed if we can't check
            Ok(false)
        }
        _ => Ok(false),
    }
}

pub async fn handle_install(
    target: String,
    server: Option<String>,
    build: bool,
    docker: bool,
    no_ui: bool,
) -> Result<()> {
    let config = Config::load()?;

    info!(target: "kepler", target = %target, server = ?server, "Starting install command");

    // Determine if target is a server name or service name
    let is_server = config.server_exists(&target);

    if is_server {
        // Target is a server name - provision it and deploy Kepler
        info!(target: "kepler", server = %target, "Target is a server name, provisioning and deploying Kepler");
        handle_provision_server(&target, &config).await?;
        // After provisioning, deploy Kepler to this server
        info!(target: "kepler", server = %target, "Deploying Kepler to server after provisioning");
        handle_install_service("kepler", Some(&target), &config, no_ui, docker).await?;
    } else {
        // Target is a service name - install/update the service
        let service = &target;
        let server_name = server.as_deref();

        // Check if service is already installed
        let already_installed = is_service_installed(&config, service, server_name).await?;

        if already_installed {
            print_warning(&format!(
                "Service '{}' is already installed. Updating instead...",
                service
            ));
        } else {
            print_info(&format!("Installing service '{}'...", service));
        }

        if build && service == "kepler" {
        info!(target: "kepler", "Building CLI before installation");
        build_kepler().await?;
            info!(target: "kepler", "Build complete");
        }

        handle_install_service(service, server_name, &config, no_ui, docker).await?;
    }

    Ok(())
}

async fn handle_provision_server(server_name: &str, config: &Config) -> Result<()> {
    info_msg(&format!("Provisioning server: {}", server_name));

    // Check if server is already provisioned
    let is_provisioned = is_server_provisioned(config, server_name).await?;

    if is_provisioned {
        print_warning(&format!(
            "Server '{}' is already provisioned. Skipping provisioning...",
            server_name
        ));
        // Server is already provisioned, just return - deployment will happen in handle_install
        return Ok(());
    }

    // Get server connection details
    let server_config = config.get_server_config(server_name).context(format!(
        "Server '{}' not found in configuration",
        server_name
    ))?;

    let host = server_config
        .local_ip
        .as_ref()
        .or_else(|| server_config.tailscale_ip.as_ref())
        .context(format!(
            "Cannot determine host for server '{}'",
            server_name
        ))?;

    let username = &config.ssh_user;

    // Get password
    let password = provision_vm::get_password(None, host);

    print_info(&format!(
        "Provisioning server '{}' at {}...",
        server_name, host
    ));
    provision_vm::provision_vm(config, host, username, &password).await?;

    print_success(&format!(
        "Server '{}' provisioned successfully",
        server_name
    ));
    Ok(())
}

async fn handle_install_service(
    service: &str,
    server: Option<&str>,
    config: &Config,
    no_ui: bool,
    docker: bool,
) -> Result<()> {
    // Ensure environment variables are loaded
    crate::config::load_env_vars()
        .context("Failed to load environment variables from 1Password")?;

    match service.to_lowercase().as_str() {
        "kepler" => {
            let target = server.unwrap_or("all");
            if docker {
                info!(target: "kepler", "Building and pushing Docker image");
                PortainerService::build_and_push_docker_image(config).await?;
                info!(target: "kepler", "Docker image built and pushed");
            }

            info!(target: "kepler", service = "kepler", target = %target, "Installing/updating Kepler");
            PortainerService::deploy_kepler_via_portainer(config, target, !no_ui).await?;
            print_success("Kepler installed/updated successfully");
        }
        "portainer" => {
            let server_opt = server.map(|s| s.to_string());
            info!(target: "kepler", service = "portainer", server = ?server_opt, "Installing/updating Portainer");
            PortainerService::deploy_portainer(config, server_opt.as_deref()).await?;
            print_success("Portainer installed/updated successfully");
        }
        "caddy" | "traefik" => {
            // Determine target server
            let caddy_server = server
                .map(|s| s.to_string())
                .or_else(|| config.caddy_server.clone())
                .context(
                    "Cannot determine Caddy server. Set CADDY_SERVER or provide server argument.",
                )?;

            info!(target: "kepler", service = "caddy", server = %caddy_server, "Installing/updating Caddy");
            info!(target: "kepler", server = %caddy_server, "Deploying to server");

            // Use deploy_with_options with skip_provision=true since we handle provisioning separately
            CaddyService::deploy_with_options(config, true).await?;
            print_success("Caddy installed/updated successfully");
        }
        _ => {
            anyhow::bail!(
                "Unknown service: {}. Supported services: kepler, portainer, caddy",
                service
            );
        }
    }

    Ok(())
}

// Test command handler - tests services and manages stacks
use super::super::args::{StackCommands, TestCommands};
use crate::config::Config;
use crate::services::portainer::api::{PortainerApiClient, PortainerStack};
use crate::services::{CloudflareService, PortainerService};
use crate::test::test_connectivity;
use crate::utils::logger::{info_msg, print_info, print_success, print_warning, start_loading};
use crate::utils::ssh::{setup_ssh_for_server, SshClient};
use anyhow::{Context, Result};
use colored::*;
use std::path::PathBuf;

pub async fn handle_test(action: Option<TestCommands>) -> Result<()> {
    let config = Config::load()?;

    match action {
        Some(TestCommands::Service { service }) => {
            handle_test_service(service, &config).await?;
        }
        Some(TestCommands::Stack { action }) => {
            handle_stack_action(action, &config).await?;
        }
        Some(TestCommands::Caddy) => {
            handle_test_caddy(&config).await?;
        }
        None => {
            // Default: test all services
            handle_test_service(None, &config).await?;
        }
    }

    Ok(())
}

async fn handle_test_service(service: Option<String>, config: &Config) -> Result<()> {
    if let Some(service_name) = service {
        info_msg(&format!("Testing service: {}", service_name));
        test_service(&service_name, config).await?;
    } else {
        info_msg("Testing all services");
        print_info("Testing all services...");
        println!();

        // Test connectivity first
        print_warning("Testing server connectivity...");
        test_connectivity(config).await?;
        println!();

        // Test each service
        let services = vec!["portainer", "cloudflare", "caddy", "adguard"];
        for service_name in services {
            print_warning(&format!("Testing {}...", service_name));
            let _ = test_service(service_name, config).await;
            println!();
        }

        print_success("All service tests complete");
    }

    Ok(())
}

async fn handle_stack_action(action: StackCommands, config: &Config) -> Result<()> {
    // Ensure environment variables are loaded
    crate::config::load_env_vars()
        .context("Failed to load environment variables from 1Password")?;

    match action {
        StackCommands::List { server } => {
            let spinner = start_loading("Listing stacks...");
            let stacks = list_stacks(config, server.as_deref()).await?;
            spinner.stop(None::<&str>);

            if stacks.is_empty() {
                print_info("No stacks found");
            } else {
                println!();
                println!("{:<30} {:<15} {:<10}", "Name", "ID", "Status");
                println!("{}", "-".repeat(55));
                for stack in stacks {
                    println!("{:<30} {:<15} {:<10}", stack.name, stack.id, "Active");
                }
            }
        }
        StackCommands::Get { name, server } => {
            let spinner = start_loading(&format!("Getting stack: {}...", name));
            let stack = get_stack(config, &name, server.as_deref()).await?;
            spinner.stop(None::<&str>);

            println!();
            println!("Stack Details:");
            println!("  Name: {}", stack.name);
            println!("  ID: {}", stack.id);
            println!("  Endpoint ID: {}", stack.endpoint_id);
            println!("  Content length: {} bytes", stack.stack_file_content.len());
        }
        StackCommands::Start { name, server } => {
            let spinner = start_loading(&format!("Starting stack: {}...", name));
            start_stack(config, &name, &server).await?;
            spinner.stop(Some(&format!("Stack '{}' started", name)));
        }
        StackCommands::Stop { name, server } => {
            let spinner = start_loading(&format!("Stopping stack: {}...", name));
            stop_stack(config, &name, &server).await?;
            spinner.stop(Some(&format!("Stack '{}' stopped", name)));
        }
    }

    Ok(())
}

async fn list_stacks(config: &Config, server: Option<&str>) -> Result<Vec<PortainerStack>> {
    let client = get_portainer_client(config, server).await?;
    let endpoints = client.list_endpoints().await?;
    let endpoint = endpoints
        .first()
        .ok_or_else(|| anyhow::anyhow!("No endpoints found in Portainer"))?;
    client.list_stacks(endpoint.id).await
}

async fn get_stack(config: &Config, name: &str, server: Option<&str>) -> Result<PortainerStack> {
    let client = get_portainer_client(config, server).await?;
    let endpoints = client.list_endpoints().await?;
    let endpoint = endpoints
        .first()
        .ok_or_else(|| anyhow::anyhow!("No endpoints found in Portainer"))?;

    let stack = client
        .get_stack_by_name(name, endpoint.id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Stack '{}' not found", name))?;

    Ok(stack)
}

async fn start_stack(config: &Config, name: &str, server: &str) -> Result<()> {
    // Get stack details to find the compose file location
    let stack = get_stack(config, name, Some(server)).await?;

    // Get target host for SSH
    let target_host = config
        .get_local_ip(server)
        .ok_or_else(|| anyhow::anyhow!("Server '{}' not found in config", server))?;

    // Setup SSH
    let ssh_key = crate::utils::ssh::setup_ssh(config)?;
    if !crate::utils::ssh::test_ssh_connection(config, &target_host, &ssh_key).await? {
        if !setup_ssh_for_server(config, &target_host, &ssh_key).await? {
            anyhow::bail!("SSH connection failed to {}", target_host);
        }
    }

    // Create SSH client
    let ssh = SshClient::new(config, &target_host, &ssh_key);

    // Find the compose file for this stack
    // Portainer stores stacks in /data/compose/{stack_id} or similar locations
    let compose_locations = vec![
        format!("/data/compose/{}", stack.id),
        format!("/mnt/user/appdata/portainer/data/compose/{}", stack.id),
        format!(
            "/var/lib/docker/volumes/portainer_data/_data/compose/{}",
            stack.id
        ),
    ];

    let mut compose_file = None;
    for location in &compose_locations {
        let check_cmd = format!("test -f {}/docker-compose.yml && echo 'found' || test -f {}/docker-compose.yaml && echo 'found'", location, location);
        if let Ok(output) = ssh.execute(&check_cmd) {
            if String::from_utf8_lossy(&output.stdout).trim() == "found" {
                // Check which file exists
                let yml_check = format!(
                    "test -f {}/docker-compose.yml && echo '{}/docker-compose.yml'",
                    location, location
                );
                let yaml_check = format!(
                    "test -f {}/docker-compose.yaml && echo '{}/docker-compose.yaml'",
                    location, location
                );

                if let Ok(yml_output) = ssh.execute(&yml_check) {
                    let path = String::from_utf8_lossy(&yml_output.stdout)
                        .trim()
                        .to_string();
                    if !path.is_empty() && path.contains("docker-compose") {
                        compose_file = Some(path);
                        break;
                    }
                }
                if let Ok(yaml_output) = ssh.execute(&yaml_check) {
                    let path = String::from_utf8_lossy(&yaml_output.stdout)
                        .trim()
                        .to_string();
                    if !path.is_empty() && path.contains("docker-compose") {
                        compose_file = Some(path);
                        break;
                    }
                }
            }
        }
    }

    let compose_file = compose_file
        .ok_or_else(|| anyhow::anyhow!("Could not find compose file for stack '{}'", name))?;

    // Start the stack using docker compose
    let compose_path = PathBuf::from(&compose_file);
    let compose_dir = compose_path
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("/");
    let start_cmd = format!(
        "cd {} && docker compose up -d 2>&1 || docker-compose up -d 2>&1",
        compose_dir
    );

    let output = ssh.execute(&start_cmd).context("Failed to start stack")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to start stack: {}", stderr);
    }

    Ok(())
}

async fn stop_stack(config: &Config, name: &str, server: &str) -> Result<()> {
    // Get stack details to find the compose file location
    let stack = get_stack(config, name, Some(server)).await?;

    // Get target host for SSH
    let target_host = config
        .get_local_ip(server)
        .ok_or_else(|| anyhow::anyhow!("Server '{}' not found in config", server))?;

    // Setup SSH
    let ssh_key = crate::utils::ssh::setup_ssh(config)?;
    if !crate::utils::ssh::test_ssh_connection(config, &target_host, &ssh_key).await? {
        if !setup_ssh_for_server(config, &target_host, &ssh_key).await? {
            anyhow::bail!("SSH connection failed to {}", target_host);
        }
    }

    // Create SSH client
    let ssh = SshClient::new(config, &target_host, &ssh_key);

    // Find the compose file for this stack
    let compose_locations = vec![
        format!("/data/compose/{}", stack.id),
        format!("/mnt/user/appdata/portainer/data/compose/{}", stack.id),
        format!(
            "/var/lib/docker/volumes/portainer_data/_data/compose/{}",
            stack.id
        ),
    ];

    let mut compose_file = None;
    for location in &compose_locations {
        let check_cmd = format!("test -f {}/docker-compose.yml && echo '{}/docker-compose.yml' || test -f {}/docker-compose.yaml && echo '{}/docker-compose.yaml'", location, location, location, location);
        if let Ok(output) = ssh.execute(&check_cmd) {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !path.is_empty() && path != "found" {
                compose_file = Some(path);
                break;
            }
        }
    }

    let compose_file = compose_file
        .ok_or_else(|| anyhow::anyhow!("Could not find compose file for stack '{}'", name))?;

    // Stop the stack using docker compose
    let compose_path = PathBuf::from(&compose_file);
    let compose_dir = compose_path
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("/");
    let stop_cmd = format!(
        "cd {} && docker compose stop 2>&1 || docker-compose stop 2>&1",
        compose_dir
    );

    let output = ssh.execute(&stop_cmd).context("Failed to stop stack")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Failed to stop stack: {}", stderr);
    }

    Ok(())
}

async fn get_portainer_client(config: &Config, server: Option<&str>) -> Result<PortainerApiClient> {
    let portainer_url = if let Some(srv) = server {
        let server_ip = config
            .get_local_ip(srv)
            .ok_or_else(|| anyhow::anyhow!("Server '{}' not found in config", srv))?;
        format!("http://{}:9000", server_ip)
    } else {
        PortainerService::get_portainer_url(config)?
    };

    // Get API key from environment
    let api_key = std::env::var("PORTAINER_API_KEY")
        .ok()
        .or_else(|| {
            // Try username/password if API key not available
            let user = std::env::var("PORTAINER_USER").ok();
            let pass = std::env::var("PORTAINER_PASSWORD").ok();
            if user.is_some() && pass.is_some() {
                None // Will use username/password
            } else {
                None
            }
        })
        .ok_or_else(|| {
            anyhow::anyhow!("PORTAINER_API_KEY or PORTAINER_USER/PORTAINER_PASSWORD must be set")
        })?;

    let user = std::env::var("PORTAINER_USER").ok();
    let pass = std::env::var("PORTAINER_PASSWORD").ok();

    PortainerApiClient::new_with_credentials(
        &portainer_url,
        &api_key,
        user.as_deref(),
        pass.as_deref(),
    )
    .await
    .context("Failed to create Portainer client")
}

async fn handle_test_caddy(config: &Config) -> Result<()> {
    use crate::utils::prepare_server_deployment;

    let caddy_server = config
        .caddy_server
        .as_ref()
        .context("CADDY_SERVER environment variable is not set")?;

    info_msg(&format!(
        "Running Caddy connectivity tests on server: {}",
        caddy_server
    ));
    println!("{}", "Running Caddy connectivity tests...".yellow());
    println!("{}", format!("Server: {}", caddy_server).cyan());
    println!();

    // Prepare deployment context to get SSH access
    let ctx = prepare_server_deployment(config, caddy_server).await?;
    let ssh = ctx.ssh;

    // Run tests in the Caddy container
    println!("{}", "=== Testing from Caddy Container ===".cyan());
    println!();

    // Check if container exists
    let check_cmd = "docker ps --filter name=caddy --format '{{.Names}}\t{{.Status}}'";
    let check_output = ssh.execute(check_cmd)?;
    let check_result = String::from_utf8_lossy(&check_output.stdout);

    if !check_result.contains("caddy") {
        print_warning("Caddy container not found");
        return Ok(());
    }

    println!("{}", format!("Container: {}", check_result.trim()).green());
    println!();

    // Build backends from config
    let backends = build_backends_from_config(config);

    if backends.is_empty() {
        print_warning("No backends found in config to test");
        return Ok(());
    }

    println!(
        "{}",
        format!("Testing {} backend(s) from config...", backends.len()).cyan()
    );
    println!();

    for (domain, backend_url, port) in &backends {
        let (ip, _) = backend_url
            .strip_prefix("http://")
            .or_else(|| backend_url.strip_prefix("https://"))
            .unwrap_or(backend_url)
            .split_once(':')
            .unwrap_or((backend_url, port));

        println!("{}", format!("Testing {} → {}", domain, backend_url).cyan());

        // Test TCP
        let tcp_cmd = format!(
            "docker exec caddy sh -c 'timeout 3 nc -zv {} {} 2>&1'",
            ip, port
        );
        let tcp_output = ssh.execute(&tcp_cmd)?;
        let tcp_result = String::from_utf8_lossy(&tcp_output.stdout);

        if tcp_result.contains("succeeded") || tcp_result.contains("open") {
            println!("{}", "  TCP: ✓ Reachable".green());
        } else {
            println!("{}", "  TCP: ✗ Unreachable".red());
            println!("{}", format!("    Output: {}", tcp_result.trim()).yellow());
        }

        // Test HTTP/HTTPS
        let protocol = if backend_url.starts_with("https://") {
            "https"
        } else {
            "http"
        };
        let http_cmd = format!(
            "docker exec caddy sh -c 'timeout 5 wget --spider --no-check-certificate -q -O /dev/null {}://{}:{} 2>&1 && echo \"OK\" || echo \"FAILED\"'",
            protocol, ip, port
        );
        let http_output = ssh.execute(&http_cmd)?;
        let http_result = String::from_utf8_lossy(&http_output.stdout)
            .trim()
            .to_string();

        if http_result.contains("OK") {
            println!(
                "{}",
                format!("  {}: ✓ Responding", protocol.to_uppercase()).green()
            );
        } else {
            println!(
                "{}",
                format!("  {}: ✗ Not responding", protocol.to_uppercase()).red()
            );
        }
        println!();
    }

    // Test host.docker.internal resolution and connectivity
    println!("{}", "=== Testing host.docker.internal ===".cyan());
    let resolve_cmd =
        "docker exec caddy sh -c 'getent hosts host.docker.internal 2>&1 || echo \"not_found\"'";
    let resolve_output = ssh.execute(resolve_cmd)?;
    let resolve_result = String::from_utf8_lossy(&resolve_output.stdout);
    println!(
        "{}",
        format!("  Resolution: {}", resolve_result.trim()).cyan()
    );

    // Test connectivity to host.docker.internal ports (common services)
    let host_ports = vec![
        ("80", "HTTP"),
        ("9000", "Portainer"),
        ("8443", "UniFi HTTPS"),
    ];
    for (port, name) in &host_ports {
        let test_cmd = format!(
            "docker exec caddy sh -c 'timeout 3 nc -zv host.docker.internal {} 2>&1'",
            port
        );
        let test_output = ssh.execute(&test_cmd)?;
        let test_result = String::from_utf8_lossy(&test_output.stdout);
        if test_result.contains("succeeded") || test_result.contains("open") {
            println!(
                "{}",
                format!("  {} (port {}): ✓ Reachable", name, port).green()
            );
        } else {
            println!(
                "{}",
                format!("  {} (port {}): ✗ Unreachable", name, port).red()
            );
            println!("{}", format!("    Output: {}", test_result.trim()).yellow());
        }
    }
    println!();

    // Check Caddy logs for errors
    println!("{}", "=== Caddy Logs (Recent Errors) ===".cyan());
    let logs_cmd = "docker logs caddy --tail 50 2>&1 | grep -E '(timeout|refused|502|dial tcp|i/o timeout|error)' | tail -10 || echo 'No recent errors found'";
    let logs_output = ssh.execute(logs_cmd)?;
    let logs_result = String::from_utf8_lossy(&logs_output.stdout);
    println!("{}", logs_result);
    println!();

    // Check network configuration
    println!("{}", "=== Network Configuration ===".cyan());
    let route_cmd = "ip route | grep '10.10.10.10' || echo 'No specific route found'";
    let route_output = ssh.execute(route_cmd)?;
    println!(
        "{}",
        format!(
            "Routes: {}",
            String::from_utf8_lossy(&route_output.stdout).trim()
        )
        .cyan()
    );

    let iptables_cmd = "iptables -t nat -L -n 2>/dev/null | grep -E '(10.10.10.10|10.10.10.214)' || echo 'No matching NAT rules found'";
    let iptables_output = ssh.execute(iptables_cmd)?;
    println!(
        "{}",
        format!(
            "iptables: {}",
            String::from_utf8_lossy(&iptables_output.stdout).trim()
        )
        .cyan()
    );

    println!();
    print_success("Tests completed");

    Ok(())
}

/// Build list of backends to test from config
fn build_backends_from_config(config: &Config) -> Vec<(String, String, String)> {
    let mut backends = Vec::new();

    // Add Portainer if configured
    if let Some(portainer_host) = &config.portainer_host {
        if let Some(portainer_ip) = config.get_local_ip(portainer_host) {
            let domain = format!("portainer.{}", config.base_domain);
            let port = config.portainer_port;
            backends.push((
                domain,
                format!("http://{}:{}", portainer_ip, port),
                port.to_string(),
            ));
        }
    }

    // Add all servers from config
    for server_name in &config.servers {
        if let Some(server_config) = config.get_server_config(server_name) {
            if let Some(local_ip) = &server_config.local_ip {
                let domain = format!("{}.{}", server_name, config.base_domain);

                // Determine backend URL based on server type
                match server_config.server_type {
                    crate::config::ServerType::OPNsense => {
                        // OPNsense uses HTTPS on port 443 (or configured port)
                        let port = server_config
                            .opnsense
                            .as_ref()
                            .and_then(|opn| opn.port)
                            .unwrap_or(443);
                        let use_https = server_config
                            .opnsense
                            .as_ref()
                            .and_then(|opn| opn.use_https)
                            .unwrap_or(true);
                        let protocol = if use_https { "https" } else { "http" };
                        let backend_url = format!("{}://{}:{}", protocol, local_ip, port);
                        backends.push((domain, backend_url, port.to_string()));
                    }
                    crate::config::ServerType::Proxmox => {
                        // Proxmox uses HTTPS on port 8006
                        let backend_url = format!("https://{}:8006", local_ip);
                        backends.push((domain, backend_url, "8006".to_string()));
                    }
                    crate::config::ServerType::Unraid => {
                        // Unraid uses HTTPS on port 443 by default, fallback to HTTP on port 80
                        // Try HTTPS first, then HTTP as fallback
                        let https_backend_url = format!("https://{}:443", local_ip);
                        let http_backend_url = format!("http://{}:80", local_ip);
                        // Add HTTPS first (primary)
                        backends.push((domain.clone(), https_backend_url, "443".to_string()));
                        // Add HTTP as fallback (will be tested if HTTPS fails)
                        backends.push((
                            format!("{}-http", domain),
                            http_backend_url,
                            "80".to_string(),
                        ));
                    }
                    crate::config::ServerType::Regular => {
                        // Regular servers - try common ports
                        // Default to HTTP on port 80
                        let backend_url = format!("http://{}:80", local_ip);
                        backends.push((domain, backend_url, "80".to_string()));
                    }
                }
            }
        }
    }

    // Add AdGuard if configured
    if let Some(adguard_ip) = &config.adguard_config.local_ip {
        let domain = format!("adguard.{}", config.base_domain);
        // AdGuard typically runs on port 80
        backends.push((
            domain,
            format!("http://{}:80", adguard_ip),
            "80".to_string(),
        ));
    }

    backends
}

async fn test_service(service: &str, config: &Config) -> Result<()> {
    match service.to_lowercase().as_str() {
        "portainer" => {
            // Ensure environment variables are loaded from 1Password
            crate::config::load_env_vars()
                .context("Failed to load environment variables from 1Password")?;

            // Test basic configuration first
            if let Ok(portainer_url) = PortainerService::get_portainer_url(config) {
                print_info(&format!("Portainer URL: {}", portainer_url));

                // Check for API key or credentials (after loading from 1Password)
                let has_api_key = std::env::var("PORTAINER_API_KEY").is_ok();
                let has_credentials = std::env::var("PORTAINER_USER").is_ok()
                    && std::env::var("PORTAINER_PASSWORD").is_ok();

                if has_api_key {
                    print_success("Portainer API key found");
                } else if has_credentials {
                    print_success("Portainer username/password found");
                } else {
                    print_warning("Portainer API key or credentials not found");
                    print_info("Run 'kepler setup portainer' to configure");
                    return Ok(());
                }

                print_success("Portainer configuration valid");
                println!();

                // Run comprehensive API tests
                print_info("Running comprehensive API tests...");
                if let Err(e) = PortainerService::test_api_operations(config).await {
                    print_warning(&format!("API tests failed: {}", e));
                }
            } else {
                print_warning("Could not determine Portainer URL");
                print_info("Set PORTAINER_URL or PORTAINER_SERVER environment variable");
            }
        }
        "cloudflare" => {
            if let Some(token) = CloudflareService::get_cloudflare_token() {
                print_success("Cloudflare API token found");
                // Test getting zone ID
                if let Ok(zone_id) =
                    CloudflareService::get_zone_id(&config.base_domain, &token).await
                {
                    print_success(&format!("Cloudflare zone ID retrieved: {}", zone_id));
                } else {
                    print_warning("Could not retrieve Cloudflare zone ID");
                }
            } else {
                print_warning("Cloudflare API token not found (run: kepler setup cloudflare)");
            }
        }
        "caddy" => {
            if let Some(caddy_server) = &config.caddy_server {
                print_info(&format!("Caddy server: {}", caddy_server));
                if config.server_exists(caddy_server) {
                    print_success("Caddy server configured");
                } else {
                    print_warning(&format!(
                        "Caddy server '{}' not found in configuration",
                        caddy_server
                    ));
                }
            } else {
                print_warning("No Caddy server configured");
            }
        }
        "adguard" => {
            if let Some(adguard_host) = &config.adguard_config.host {
                print_info(&format!("AdGuard host: {}", adguard_host));
                if let Some(local_ip) = &config.adguard_config.local_ip {
                    print_info(&format!("AdGuard local IP: {}", local_ip));
                }
                print_success("AdGuard configuration found");
            } else {
                print_warning("No AdGuard host configured");
            }
        }
        _ => {
            print_warning(&format!("Unknown service: {}", service));
            print_info("Available services: portainer, cloudflare, caddy, adguard");
        }
    }
    Ok(())
}

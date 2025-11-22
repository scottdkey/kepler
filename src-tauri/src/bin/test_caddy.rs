#![cfg(feature = "cli")]

use anyhow::{Context, Result};
use colored::*;
use kepler::config::Config;
use kepler::utils::prepare_server_deployment;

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

    // Add UniFi if it's discovered (typically on port 8443)
    // Check if any server has UniFi running (this is typically discovered, not configured)
    // For now, we'll skip this as it requires discovery logic

    backends
}

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::load()?;

    let caddy_server = config
        .caddy_server
        .as_ref()
        .context("CADDY_SERVER environment variable is not set")?;

    println!("{}", "Running Caddy connectivity tests...".yellow());
    println!("{}", format!("Server: {}", caddy_server).cyan());
    println!();

    // Prepare deployment context to get SSH access
    let ctx = prepare_server_deployment(&config, caddy_server).await?;
    let ssh = ctx.ssh;

    // Run tests in the Caddy container
    println!("{}", "=== Testing from Caddy Container ===".cyan());
    println!();

    // Check if container exists
    let check_cmd = "docker ps --filter name=caddy --format '{{.Names}}\t{{.Status}}'";
    let check_output = ssh.execute(check_cmd)?;
    let check_result = String::from_utf8_lossy(&check_output.stdout);

    if !check_result.contains("caddy") {
        println!("{}", "⚠ Error: Caddy container not found".red());
        return Ok(());
    }

    println!("{}", format!("Container: {}", check_result.trim()).green());
    println!();

    // Build backends from config
    let backends = build_backends_from_config(&config);

    if backends.is_empty() {
        println!("{}", "⚠ No backends found in config to test".yellow());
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
    println!("{}", "✓ Tests completed".green());

    Ok(())
}

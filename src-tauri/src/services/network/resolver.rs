use anyhow::Result;
use crate::config::Config;
use std::process::Command;

#[derive(Debug, Clone)]
pub enum ResolvedTarget {
    Fqdn(String),           // Use FQDN for SSH (DNS resolved successfully)
    TailscaleHostname(String), // Use Tailscale hostname for SSH (DNS failed, but Tailscale works)
    Ip(String),             // Use IP directly (from env var)
}

/// Resolve hostname to a target for SSH connection
/// Tries DNS first, then local IP, then Tailscale hostname, then Tailscale IP
pub async fn resolve_hostname(fqdn: &str, config: &Config, hostname: &str) -> Result<Option<ResolvedTarget>> {
    // Try DNS resolution first (primary domain)
    let resolved = try_resolve_dns(fqdn).await?;
    if let Some(ip) = resolved {
        // DNS worked, use FQDN for SSH
        // But if it resolved to a local IP, we can use that directly for better reliability
        if ip.starts_with("10.") || ip.starts_with("192.168.") {
            // Prefer local IP for local network connections
            if let Some(local_ip) = config.get_local_ip(hostname) {
                return Ok(Some(ResolvedTarget::Ip(local_ip)));
            }
        }
        return Ok(Some(ResolvedTarget::Fqdn(fqdn.to_string())));
    }
    
    // DNS failed, try local IP from config (for local network deployment)
    if let Some(local_ip) = config.get_local_ip(hostname) {
        return Ok(Some(ResolvedTarget::Ip(local_ip)));
    }
    
    // Try Tailscale machine name as fallback (if TAILNET_NAME is set)
    if let Some(_) = config.tailnet_name {
        let tailscale_hostname = config.get_tailscale_hostname(hostname);
        let resolved = try_resolve_dns(&tailscale_hostname).await?;
        if let Some(ip) = resolved {
            if ip.starts_with("100.") {
                // Tailscale hostname resolves, use it for SSH
                return Ok(Some(ResolvedTarget::TailscaleHostname(tailscale_hostname)));
            }
        }
    }
    
    // Fallback to Tailscale IP from environment variable
    if let Some(ip) = config.get_tailscale_ip(hostname) {
        return Ok(Some(ResolvedTarget::Ip(ip)));
    }
    
    Ok(None)
}

/// Try to resolve a hostname via DNS (using host or dig command)
/// This queries DNS servers directly, not /etc/hosts
pub async fn try_resolve_dns(hostname: &str) -> Result<Option<String>> {
    // Query DNS servers directly (AdGuard, Tailscale MagicDNS, or router DNS)
    // This works for both local network (AdGuard) and Tailscale network (MagicDNS)
    // We do NOT check /etc/hosts - let DNS handle resolution
    
    // Try host command (queries DNS servers)
    // On local network: uses AdGuard/router DNS → returns local IP (10.10.10.x)
    // On Tailscale network: uses Tailscale MagicDNS → returns Tailscale IP (100.x.x.x)
    let output = Command::new("host")
        .arg(hostname)
        .output();
    
    if let Ok(output) = output {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            // Parse output like "hostname has address 10.10.10.130" or "hostname has address 100.x.x.x"
            for line in stdout.lines() {
                if line.contains("has address") {
                    if let Some(ip) = line.split_whitespace().last() {
                        // Validate it's a valid IP
                        if ip.parse::<std::net::IpAddr>().is_ok() {
                            return Ok(Some(ip.to_string()));
                        }
                    }
                }
            }
        }
    }
    
    // Fallback: Try dig command (more reliable DNS query)
    let output = Command::new("dig")
        .arg("+short")
        .arg(hostname)
        .arg("A")
        .output();
    
    if let Ok(output) = output {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let trimmed = line.trim();
                // Skip empty lines and comments
                if !trimmed.is_empty() && !trimmed.starts_with(';') {
                    // Validate it's a valid IP
                    if trimmed.parse::<std::net::IpAddr>().is_ok() {
                        return Ok(Some(trimmed.to_string()));
                    }
                }
            }
        }
    }
    
    Ok(None)
}


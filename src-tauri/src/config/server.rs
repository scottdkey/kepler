use crate::config::types::*;
use anyhow::Result;
use std::env;

impl Config {
    /// Get server configuration for a specific hostname
    pub fn get_server_config(&self, hostname: &str) -> Option<&ServerConfig> {
        self.server_configs.get(hostname)
    }

    /// Get local IP for a hostname (with inference fallback)
    pub fn get_local_ip(&self, hostname: &str) -> Option<String> {
        // First try config file
        if let Some(ip) = self
            .get_server_config(hostname)
            .and_then(|c| c.local_ip.clone())
        {
            return Some(ip);
        }

        // Then try environment variable
        if let Ok(ip) = env::var(&format!("{}_LOCAL_IP", hostname.to_uppercase())) {
            return Some(ip);
        }

        // Try to infer from DNS (local network)
        if let Ok(Some(ip)) = self.infer_local_ip(hostname) {
            return Some(ip);
        }

        None
    }

    /// Get Tailscale IP for a hostname (with inference fallback)
    pub fn get_tailscale_ip(&self, hostname: &str) -> Option<String> {
        // First try config file
        if let Some(ip) = self
            .get_server_config(hostname)
            .and_then(|c| c.tailscale_ip.clone())
        {
            return Some(ip);
        }

        // Then try environment variable
        if let Ok(ip) = env::var(&format!("{}_TAILSCALE_IP", hostname.to_uppercase())) {
            return Some(ip);
        }

        // Try to infer from Tailscale hostname
        if let Ok(Some(ip)) = self.infer_tailscale_ip(hostname) {
            return Some(ip);
        }

        None
    }

    /// Infer local IP by resolving FQDN via DNS (should return local network IP)
    pub fn infer_local_ip(&self, hostname: &str) -> Result<Option<String>> {
        use std::process::Command;

        let fqdn = self.get_fqdn(hostname);

        // Try DNS resolution - on local network this should return local IP
        let output = Command::new("host").arg(&fqdn).output();

        if let Ok(output) = output {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if line.contains("has address") {
                        if let Some(ip) = line.split_whitespace().last() {
                            // Check if it's a local IP (not Tailscale)
                            if ip.starts_with("10.") || ip.starts_with("192.168.") {
                                if ip.parse::<std::net::IpAddr>().is_ok() {
                                    return Ok(Some(ip.to_string()));
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// Infer Tailscale IP by resolving Tailscale hostname
    pub fn infer_tailscale_ip(&self, hostname: &str) -> Result<Option<String>> {
        use std::process::Command;

        let tailscale_hostname = self.get_tailscale_hostname(hostname);

        // Try to resolve Tailscale hostname
        let output = Command::new("host").arg(&tailscale_hostname).output();

        if let Ok(output) = output {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if line.contains("has address") {
                        if let Some(ip) = line.split_whitespace().last() {
                            // Check if it's a Tailscale IP
                            if ip.starts_with("100.") {
                                if ip.parse::<std::net::IpAddr>().is_ok() {
                                    return Ok(Some(ip.to_string()));
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// Get FQDN for a hostname
    pub fn get_fqdn(&self, hostname: &str) -> String {
        format!("{}.{}", hostname, self.base_domain)
    }

    /// Get Tailscale hostname for a hostname
    pub fn get_tailscale_hostname(&self, hostname: &str) -> String {
        if let Some(ref tailnet) = self.tailnet_name {
            format!("{}.{}", hostname, tailnet)
        } else {
            // Default Tailscale format if tailnet not specified
            format!("{}.ts.net", hostname)
        }
    }

    /// Check if a server exists in the configuration
    pub fn server_exists(&self, hostname: &str) -> bool {
        self.servers.contains(&hostname.to_string())
    }

    /// Check if a server is an Unraid server
    pub fn is_unraid(&self, hostname: &str) -> bool {
        self.get_server_config(hostname)
            .map(|c| matches!(c.server_type, ServerType::Unraid))
            .unwrap_or(false)
    }

    /// Get Unraid configuration for a hostname
    /// If not explicitly configured, attempts to construct it from available server info
    pub fn get_unraid_config(&self, hostname: &str) -> Option<UnraidConfig> {
        // First try to get explicit config
        if let Some(config) = self.get_server_config(hostname) {
            if let Some(ref unraid) = config.unraid {
                return Some(unraid.clone());
            }
        }

        // If server exists but no Unraid config, try to construct it
        if self.server_exists(hostname) {
            // Check if this should be an Unraid server (has token or URL set)
            let has_token = env::var(&format!("{}_UNRAID_AUTH_TOKEN", hostname.to_uppercase()))
                .ok()
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    env::var(&format!("{}_UNRAID_TOKEN", hostname.to_uppercase()))
                        .ok()
                        .filter(|s| !s.is_empty())
                })
                .is_some();

            let has_url = env::var(&format!("{}_UNRAID_URL", hostname.to_uppercase()))
                .ok()
                .filter(|s| !s.is_empty())
                .is_some();

            // Only construct config if token or URL is explicitly set, or if we can construct URL from IPs
            if has_token
                || has_url
                || self.get_local_ip(hostname).is_some()
                || self.get_tailscale_ip(hostname).is_some()
            {
                // Try to get URL from environment variable first
                let unraid_url = env::var(&format!("{}_UNRAID_URL", hostname.to_uppercase()))
                    .ok()
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        // Construct from local IP or FQDN
                        if let Some(local_ip) = self.get_local_ip(hostname) {
                            Some(format!("http://{}", local_ip))
                        } else if let Some(tailscale_ip) = self.get_tailscale_ip(hostname) {
                            Some(format!("http://{}", tailscale_ip))
                        } else {
                            Some(format!("http://{}.{}", hostname, self.base_domain))
                        }
                    });

                // Support both UNRAID_TOKEN and UNRAID_AUTH_TOKEN for backwards compatibility
                let graphql_token =
                    env::var(&format!("{}_UNRAID_AUTH_TOKEN", hostname.to_uppercase()))
                        .ok()
                        .or_else(|| {
                            env::var(&format!("{}_UNRAID_TOKEN", hostname.to_uppercase())).ok()
                        })
                        .filter(|s| !s.is_empty());

                if let Some(url) = unraid_url {
                    return Some(UnraidConfig {
                        url,
                        graphql_auth_token: graphql_token,
                    });
                }
            }
        }

        None
    }
}

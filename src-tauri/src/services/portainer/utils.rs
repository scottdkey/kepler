use crate::config::Config;
use anyhow::{Context, Result};

/// Get Portainer URL from PORTAINER_URL env var, PORTAINER_SERVER env var, or config
/// Supports direct URLs (e.g., http://10.10.10.14:9000) or server names
pub fn get_portainer_url(config: &Config) -> Result<String> {
    // First, check if PORTAINER_URL is set (direct URL)
    if let Ok(url) = std::env::var("PORTAINER_URL") {
        if !url.trim().is_empty() {
            // Normalize the URL
            let normalized = if url.starts_with("http://") || url.starts_with("https://") {
                url.trim_end_matches('/').to_string()
            } else {
                format!("http://{}", url.trim_end_matches('/'))
            };
            return Ok(normalized);
        }
    }

    // Get server name from PORTAINER_SERVER
    let server_name = std::env::var("PORTAINER_SERVER")
        .or_else(|_| {
            config
                .portainer_host
                .as_ref()
                .map(|s| s.clone())
                .ok_or_else(|| anyhow::anyhow!("PORTAINER_SERVER not set"))
        })
        .context("PORTAINER_SERVER must be set. Make sure it's in your 1Password item.")?;

    if !config.server_exists(&server_name) {
        anyhow::bail!(
            "PORTAINER_SERVER ({}) is not in DOCKER_HOSTS list. Available: {:?}",
            server_name,
            config.servers
        );
    }

    // Construct URL from server IP
    let ip = config.get_local_ip(&server_name).context(format!(
        "Cannot determine IP for Portainer server: {}. Make sure {}_LOCAL_IP is set.",
        server_name,
        server_name.to_uppercase()
    ))?;

    // Default Portainer port is 9000
    Ok(format!("http://{}:9000", ip))
}

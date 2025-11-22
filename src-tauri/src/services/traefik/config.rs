// Traefik configuration helpers
use crate::config::Config;
use anyhow::Result;

/// Get Traefik IP address from config or environment
pub fn get_traefik_ip(_config: &Config, _server: &str) -> Result<String> {
    // First check for explicit TRAEFIK_IP environment variable
    if let Ok(traefik_ip) = std::env::var("TRAEFIK_IP") {
        return Ok(traefik_ip);
    }

    // Default to 10.10.10.214 (as specified by user)
    Ok("10.10.10.214".to_string())
}

/// Get Traefik subnet from IP or environment
pub fn get_traefik_subnet(traefik_ip: &str) -> String {
    std::env::var("TRAEFIK_SUBNET").unwrap_or_else(|_| {
        let parts: Vec<&str> = traefik_ip.split('.').collect();
        if parts.len() == 4 {
            format!("{}.{}.{}.0/24", parts[0], parts[1], parts[2])
        } else {
            "10.10.10.0/24".to_string()
        }
    })
}

/// Create Traefik environment file content
pub fn create_traefik_env(
    config: &Config,
    traefik_ip: &str,
    interface: &str,
    subnet: &str,
    remote_hosts: &[(String, String)],
) -> Result<String> {
    let mut env_content = format!(
        "TRAEFIK_IP={}\nTRAEFIK_INTERFACE={}\nTRAEFIK_SUBNET={}\nACME_EMAIL={}\n",
        traefik_ip, interface, subnet, config.caddy_acme_email
    );

    // Add Cloudflare credentials (prefer API token over email/key)
    if let Ok(cf_token) = std::env::var("CF_DNS_API_TOKEN") {
        env_content.push_str(&format!("CF_DNS_API_TOKEN={}\n", cf_token));
    } else {
        // Fall back to email + API key if token not provided
        if let Ok(cf_email) = std::env::var("CF_API_EMAIL") {
            env_content.push_str(&format!("CF_API_EMAIL={}\n", cf_email));
        }
        if let Ok(cf_key) = std::env::var("CF_API_KEY") {
            env_content.push_str(&format!("CF_API_KEY={}\n", cf_key));
        }
    }

    if !remote_hosts.is_empty() {
        let endpoints_str = remote_hosts
            .iter()
            .map(|(name, endpoint)| format!("{}:{}", name, endpoint))
            .collect::<Vec<_>>()
            .join(",");
        env_content.push_str(&format!("REMOTE_DOCKER_HOSTS={}\n", endpoints_str));
    }

    Ok(env_content)
}

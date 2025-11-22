// Caddy configuration helpers
use crate::config::Config;
use anyhow::Result;

/// Get Caddy IP address from config or environment
pub fn get_caddy_ip(config: &Config, server: &str) -> Result<String> {
    // First check for explicit CADDY_IP environment variable
    if let Ok(caddy_ip) = std::env::var("CADDY_IP") {
        return Ok(caddy_ip);
    }

    // Use the server's local IP from config via the get_local_ip method
    // This method already handles finding the server in the Vec and returning its local_ip
    if let Some(local_ip) = config.get_local_ip(server) {
        return Ok(local_ip);
    }

    anyhow::bail!("Could not determine Caddy IP for server '{}'. Please set CADDY_IP environment variable or configure local_ip for the server in kepler.yaml", server);
}

/// Get Caddy subnet from IP or environment
pub fn get_caddy_subnet(caddy_ip: &str) -> String {
    std::env::var("CADDY_SUBNET").unwrap_or_else(|_| {
        let parts: Vec<&str> = caddy_ip.split('.').collect();
        if parts.len() == 4 {
            format!("{}.{}.{}.0/24", parts[0], parts[1], parts[2])
        } else {
            "10.10.10.0/24".to_string()
        }
    })
}

/// Generate Caddyfile content
pub fn generate_caddyfile(config: &Config, _caddy_ip: &str) -> Result<String> {
    let base_domain = &config.base_domain;
    let mut caddyfile = String::new();

    // Global options
    caddyfile.push_str("# Global options\n");
    caddyfile.push_str("{\n");
    caddyfile.push_str("    # Email for Let's Encrypt\n");
    caddyfile.push_str(&format!("    email {}\n", config.caddy_acme_email));
    caddyfile.push_str("    # Automatic HTTPS is enabled by default\n");
    caddyfile.push_str("}\n\n");

    // HTTP to HTTPS redirect
    caddyfile.push_str("# Redirect HTTP to HTTPS\n");
    caddyfile.push_str(":80 {\n");
    caddyfile.push_str("    redir https://{host}{uri} permanent\n");
    caddyfile.push_str("}\n\n");

    // Services from CADDY_SERVICES environment variable
    // Format: NAME:IP:PORT:USE_HTTPS (comma-separated)
    // Or backward compatible: NAME:IP:PORT (defaults to HTTP)
    if let Ok(services_str) =
        std::env::var("CADDY_SERVICES").or_else(|_| std::env::var("TRAEFIK_SERVICES"))
    // Backward compatibility
    {
        if !services_str.trim().is_empty() {
            caddyfile.push_str("# Services from CADDY_SERVICES\n");
            for service_str in services_str.split(',') {
                let service_str = service_str.trim();
                if service_str.is_empty() {
                    continue;
                }

                let parts: Vec<&str> = service_str.split(':').collect();
                if parts.len() >= 3 {
                    let name = parts[0].trim();
                    let ip = parts[1].trim();
                    let port = parts[2].trim();
                    let use_https = if parts.len() >= 4 {
                        parts[3].trim().parse::<bool>().unwrap_or(false)
                    } else {
                        false
                    };

                    let hostname = format!("{}.{}", name, base_domain);
                    let backend_scheme = if use_https { "https" } else { "http" };
                    let backend_url = format!("{}://{}:{}", backend_scheme, ip, port);

                    caddyfile.push_str(&format!("{} {{\n", hostname));

                    // Use Cloudflare DNS challenge for Let's Encrypt if token is available
                    // Note: Requires Caddy built with github.com/caddy-dns/cloudflare plugin
                    // The plugin auto-detects the zone from the domain
                    if let Ok(_) = std::env::var("CF_DNS_API_TOKEN") {
                        caddyfile.push_str("    tls {\n");
                        caddyfile.push_str("        dns cloudflare {env.CF_DNS_API_TOKEN}\n");
                        caddyfile.push_str("    }\n");
                    } else {
                        // Use HTTP-01 challenge (default, works if port 80 is accessible)
                        caddyfile.push_str(
                            "    # TLS will be automatically configured via HTTP-01 challenge\n",
                        );
                    }

                    caddyfile.push_str(&format!("    reverse_proxy {} {{\n", backend_url));
                    if use_https {
                        caddyfile.push_str("        transport http {\n");
                        caddyfile.push_str("            tls_insecure_skip_verify\n");
                        caddyfile.push_str("        }\n");
                    }
                    caddyfile.push_str("    }\n");
                    caddyfile.push_str("}\n\n");
                }
            }
        }
    }

    // Docker labels integration
    // Caddy will automatically discover services with caddy.* labels
    caddyfile.push_str("# Docker labels integration\n");
    caddyfile.push_str("# Services with caddy.* labels will be automatically discovered\n");
    caddyfile.push_str("# Example labels:\n");
    caddyfile.push_str("#   caddy.hostname=service.example.com\n");
    caddyfile.push_str("#   caddy.reverse_proxy=localhost:8080\n");

    Ok(caddyfile)
}

/// Create Caddy environment file content
pub fn create_caddy_env(config: &Config, caddy_ip: &str) -> Result<String> {
    let mut env_content = format!(
        "CADDY_IP={}\nACME_EMAIL={}\nBASE_DOMAIN={}\n",
        caddy_ip, config.caddy_acme_email, config.base_domain
    );

    // Add Cloudflare credentials (optional, for DNS challenge)
    if let Ok(cf_token) = std::env::var("CF_DNS_API_TOKEN") {
        env_content.push_str(&format!("CF_DNS_API_TOKEN={}\n", cf_token));
    }

    Ok(env_content)
}

// AdGuard Home DNS rewrite management
use crate::config::Config;
use anyhow::Result;
use colored::*;
use std::collections::HashMap;

/// Configure DNS records via AdGuard Home API
/// This is for LOCAL network DNS, so we should use local IPs (e.g., 10.10.10.130)
pub async fn set_adguard_dns_via_api(
    adguard_host: &str,
    username: &str,
    password: &str,
    config: &Config,
    server_ips: &HashMap<String, String>,
    domains: Option<&[String]>,
) -> Result<()> {
    // For AdGuard Home (local network), we want to use LOCAL IPs, not Tailscale IPs
    let mut local_ips = HashMap::new();

    for server in &config.servers {
        // Try to get local IP from env var (e.g., MAPLE_LOCAL_IP, WILLOW_LOCAL_IP)
        let local_ip_env = format!("{}_LOCAL_IP", server.to_uppercase());
        if let Ok(local_ip) = std::env::var(&local_ip_env) {
            local_ips.insert(server.clone(), local_ip);
        } else if let Some(provided_ip) = server_ips.get(server) {
            // Check if the provided IP is already a local IP (10.x, 192.168.x)
            if provided_ip.starts_with("10.") || provided_ip.starts_with("192.168.") {
                local_ips.insert(server.clone(), provided_ip.clone());
            } else {
                // It's a Tailscale IP (100.x) - we need a local IP
                println!(
                    "{}",
                    format!(
                        "  ⚠ {} has Tailscale IP {} but no local IP set",
                        server, provided_ip
                    )
                    .yellow()
                );
                println!(
                    "{}",
                    format!(
                        "  Set {}_LOCAL_IP environment variable for local network DNS",
                        server.to_uppercase()
                    )
                    .yellow()
                );
            }
        }
    }

    if local_ips.is_empty() {
        anyhow::bail!(
            "No local IPs found for AdGuard DNS setup.\n\
            For local network DNS, set environment variables like:\n\
            - MAPLE_LOCAL_IP=10.10.10.130\n\
            - WILLOW_LOCAL_IP=10.10.10.131\n\
            \n\
            These should be the LOCAL network IPs (10.x or 192.168.x), not Tailscale IPs (100.x)."
        );
    }
    use reqwest::Client;

    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .danger_accept_invalid_certs(true) // Allow self-signed certs
        .build()?;

    // AdGuard Home API base URL - ensure it has a protocol
    // If it's a domain name (not an IP), try to resolve it to an IP address
    // since DNS might not work if Caddy isn't running yet
    let base_url = if adguard_host.starts_with("http://") || adguard_host.starts_with("https://") {
        if adguard_host.ends_with('/') {
            adguard_host.trim_end_matches('/').to_string()
        } else {
            adguard_host.to_string()
        }
    } else {
        // Default to http:// if no protocol specified
        let host = if adguard_host.ends_with('/') {
            adguard_host.trim_end_matches('/')
        } else {
            adguard_host
        };
        format!("http://{}", host)
    };

    // If the host is a domain name (not an IP), try to resolve it
    // Extract hostname from URL
    let hostname = base_url
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("");

    // Check if it's a domain name (contains dots and not an IP)
    // If so, try to use the configured local IP from config if available
    // This is needed because DNS might not resolve if Caddy isn't running yet
    let final_base_url = if hostname.contains('.') && !hostname.parse::<std::net::IpAddr>().is_ok()
    {
        if let Some(adguard_local_ip) = config.adguard_config.local_ip.as_ref() {
            // Use the configured local IP
            println!(
                "{}",
                format!(
                    "  Using configured AdGuard IP {} instead of {} (DNS may not be available)",
                    adguard_local_ip, hostname
                )
                .yellow()
            );
            base_url.replace(hostname, adguard_local_ip)
        } else {
            base_url
        }
    } else {
        base_url
    };

    // Authenticate and get session token
    let auth_url = format!("{}/control/login", final_base_url);
    let auth_body = serde_json::json!({
        "name": username,
        "password": password
    });

    println!(
        "{}",
        format!("  Connecting to AdGuard Home at {}...", final_base_url).yellow()
    );

    let auth_response = client
        .post(&auth_url)
        .json(&auth_body)
        .send()
        .await
        .map_err(|e| {
            anyhow::anyhow!(
                "Failed to connect to AdGuard Home API at {}: {}\n  Check that:\n  - ADGUARD_HOST is correct (current: {})\n  - AdGuard Home is running and accessible\n  - Port is correct (usually 80 or 3000)\n  - Firewall allows connections",
                final_base_url, e, adguard_host
            )
        })?;

    if !auth_response.status().is_success() {
        anyhow::bail!(
            "AdGuard Home authentication failed: {}",
            auth_response.status()
        );
    }

    // Extract session cookie from response
    let cookies: Vec<_> = auth_response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|h| h.to_str().ok())
        .collect();

    let session_cookie = cookies
        .iter()
        .find(|c| c.contains("agh_session"))
        .and_then(|c| c.split(';').next())
        .ok_or_else(|| anyhow::anyhow!("No session cookie received from AdGuard Home"))?;

    println!("{}", "  ✓ Authenticated with AdGuard Home".green());

    // Get existing DNS rewrites
    let list_url = format!("{}/control/rewrite/list", final_base_url);
    let list_response = client
        .get(&list_url)
        .header("Cookie", session_cookie)
        .send()
        .await?;

    let existing_rewrites: serde_json::Value = if list_response.status().is_success() {
        list_response
            .json()
            .await
            .unwrap_or_else(|_| serde_json::json!([]))
    } else {
        serde_json::json!([])
    };

    // Build DNS rewrites to add
    // Since Traefik is the reverse proxy, we only need ONE DNS rewrite pointing to Traefik's IP
    // Traefik will handle routing all services based on Host headers
    let mut records_added = 0;
    let mut records_to_add = Vec::new();

    // Get Caddy IP - this is the only IP we need for DNS rewrites
    let caddy_ip = server_ips
        .get("caddy")
        .or_else(|| config.caddy_server.as_ref().and_then(|s| local_ips.get(s)))
        .or_else(|| local_ips.values().next());

    if let Some(ip) = caddy_ip {
        // AdGuard Home may not support wildcard rewrites properly, so create individual records
        // for each service domain. Use the provided domains list if available, otherwise fall back
        // to a hardcoded list for backward compatibility.

        // If domains are provided, use them; otherwise use a fallback list
        let domains_to_use: Vec<String> = if let Some(provided_domains) = domains {
            println!(
                "{}",
                format!(
                    "  Using {} domain(s) extracted from Caddyfile",
                    provided_domains.len()
                )
                .cyan()
            );
            provided_domains.to_vec()
        } else {
            println!(
                "{}",
                "  Using fallback domain list (Caddyfile domains not provided)".yellow()
            );
            // Fallback: create records for common services that might be in the Caddyfile
            let common_services = vec![
                "caddy",
                "portainer",
                "adguard",
                "loki",
                "opn",
                "kepler",
                "willow",
                "maple",
            ];
            common_services
                .iter()
                .map(|service| format!("{}.{}", service, config.base_domain))
                .collect()
        };

        println!(
            "{}",
            format!(
                "  Creating DNS rewrites for {} domain(s) pointing to {}",
                domains_to_use.len(),
                ip
            )
            .cyan()
        );

        // Create individual DNS rewrites for each domain
        for domain in &domains_to_use {
            records_to_add.push((
                domain.clone(),
                ip.clone(),
                format!("{} service via Caddy", domain),
            ));
        }

        // Also add the base domain itself
        records_to_add.push((
            config.base_domain.clone(),
            ip.clone(),
            "Base domain via Caddy".to_string(),
        ));
    } else {
        anyhow::bail!("Could not determine Caddy IP for DNS rewrites");
    }

    // Check which records already exist and their current IPs
    let mut existing_rewrites_map: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    if let Some(rewrites) = existing_rewrites.as_array() {
        for rewrite in rewrites {
            if let (Some(domain), Some(answer)) = (
                rewrite.get("domain").and_then(|d| d.as_str()),
                rewrite.get("answer").and_then(|a| a.as_str()),
            ) {
                existing_rewrites_map.insert(domain.to_string(), answer.to_string());
            }
        }
    }

    // Add new DNS rewrites or update existing ones with wrong IPs
    println!(
        "{}",
        format!("  Processing {} DNS rewrite(s)...", records_to_add.len()).cyan()
    );
    for (domain, ip, description) in records_to_add {
        println!(
            "{}",
            format!("  Configuring: {} → {} ({})", domain, ip, description).cyan()
        );
        // Check if rewrite already exists
        if let Some(existing_ip) = existing_rewrites_map.get(&domain) {
            if existing_ip == &ip {
                // Already correct, skip
                println!(
                    "{}",
                    format!("    ✓ Already correct: {} → {}", domain, ip).green()
                );
                continue;
            } else {
                // IP is wrong, need to update it
                println!(
                    "{}",
                    format!(
                        "    ⚠ Wrong IP detected: {} → {} (updating to {})",
                        domain, existing_ip, ip
                    )
                    .yellow()
                );
                println!(
                    "{}",
                    format!("  Updating DNS rewrite: {} → {}", domain, ip).yellow()
                );

                // Delete the old rewrite
                let delete_url = format!("{}/control/rewrite/delete", final_base_url);
                let delete_body = serde_json::json!({
                    "domain": domain
                });

                let delete_response = client
                    .post(&delete_url)
                    .header("Cookie", session_cookie)
                    .json(&delete_body)
                    .send()
                    .await?;

                if !delete_response.status().is_success() {
                    let error_text = delete_response.text().await.unwrap_or_default();
                    println!(
                        "{}",
                        format!(
                            "  ⚠ Failed to delete old DNS rewrite {}: {}",
                            domain, error_text
                        )
                        .yellow()
                    );
                    continue;
                }
            }
        }

        let rewrite_url = format!("{}/control/rewrite/add", final_base_url);
        let rewrite_body = serde_json::json!({
            "domain": domain,
            "answer": ip,
            "enabled": true
        });

        let rewrite_response = client
            .post(&rewrite_url)
            .header("Cookie", session_cookie)
            .json(&rewrite_body)
            .send()
            .await?;

        if rewrite_response.status().is_success() {
            println!(
                "{}",
                format!(
                    "  ✓ Added DNS rewrite: {} → {} ({})",
                    domain, ip, description
                )
                .green()
            );
            records_added += 1;
        } else {
            let error_text = rewrite_response.text().await.unwrap_or_default();
            println!(
                "{}",
                format!(
                    "  ⚠ Failed to add DNS rewrite {} → {}: {}",
                    domain, ip, error_text
                )
                .yellow()
            );
        }
    }

    if records_added > 0 {
        println!(
            "{}",
            format!(
                "  ✓ Successfully added {} DNS rewrite(s) to AdGuard Home",
                records_added
            )
            .green()
        );
    } else {
        println!(
            "{}",
            "  ℹ No new DNS rewrites needed (all already exist)".cyan()
        );
    }

    // Remove individual service DNS rewrites (they should all go through Caddy)
    println!(
        "{}",
        "  Removing individual service DNS rewrites...".yellow()
    );

    Ok(())
}

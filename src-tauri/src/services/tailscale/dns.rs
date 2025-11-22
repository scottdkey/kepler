use super::api::{get_device_ip, get_tailnet_name};
use anyhow::{Context, Result};
use colored::*;
use reqwest::Client;

/// Create or update a DNS A record in Tailscale
pub async fn create_dns_record(
    api_url: &str,
    domain: &str,
    ip: &str,
    api_key: &str,
) -> Result<bool> {
    let client = Client::new();

    // Get tailnet name (required for API endpoint)
    let tailnet = get_tailnet_name(api_key).await?;

    // Tailscale DNS API endpoint (requires tailnet name)
    let url = format!("{}/api/v2/tailnet/{}/dns/records", api_url, tailnet);

    // Extract subdomain and root domain
    let root_domain = domain
        .split('.')
        .rev()
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join(".");
    let subdomain = domain
        .strip_suffix(&format!(".{}", root_domain))
        .unwrap_or("@");

    // Check if record already exists
    let list_response = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .send()
        .await?;

    let mut existing_record_id = None;
    if list_response.status().is_success() {
        let list_result: serde_json::Value = list_response.json().await?;
        if let Some(records) = list_result.get("records").and_then(|r| r.as_array()) {
            for record in records {
                if let Some(name) = record.get("name").and_then(|n| n.as_str()) {
                    if name == subdomain || (subdomain == "@" && name == root_domain) {
                        if let Some(record_type) = record.get("type").and_then(|t| t.as_str()) {
                            if record_type == "A" {
                                if let Some(id) = record.get("id").and_then(|i| i.as_str()) {
                                    existing_record_id = Some(id.to_string());
                                    // Check if IP matches
                                    if let Some(addrs) =
                                        record.get("addrs").and_then(|a| a.as_array())
                                    {
                                        if let Some(existing_ip) =
                                            addrs.first().and_then(|a| a.as_str())
                                        {
                                            if existing_ip == ip {
                                                println!(
                                                    "{}",
                                                    format!("  ✓ Tailscale DNS record {} → {} already exists", domain, ip).green()
                                                );
                                                return Ok(false);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Prepare payload
    let record_name = if subdomain == "@" {
        root_domain.clone()
    } else {
        domain.to_string()
    };

    let payload = serde_json::json!({
        "name": record_name,
        "type": "A",
        "addrs": [ip]
    });

    // Determine if this is an update or create before moving existing_record_id
    let is_update = existing_record_id.is_some();

    let response = if let Some(record_id) = existing_record_id {
        // Update existing record
        let update_url = format!("{}/{}", url, record_id);
        client
            .put(&update_url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .context("Failed to update Tailscale DNS record")?
    } else {
        // Create new record
        client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .context("Failed to create Tailscale DNS record")?
    };

    let status = response.status();
    if !status.is_success() {
        let error_text = response.text().await.unwrap_or_default();
        anyhow::bail!("Tailscale API error (status {}): {}", status, error_text);
    }

    let result: serde_json::Value = response
        .json()
        .await
        .context("Failed to parse Tailscale API response")?;

    if let Some(success) = result.get("success").and_then(|s| s.as_bool()) {
        if !success {
            let errors = result
                .get("errors")
                .and_then(|e| e.as_array())
                .map(|e| {
                    e.iter()
                        .filter_map(|err| err.get("message").and_then(|m| m.as_str()))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_else(|| "Unknown error".to_string());
            anyhow::bail!("Tailscale API error: {}", errors);
        }
    }

    let action = if is_update { "Updated" } else { "Created" };
    println!(
        "{}",
        format!("  ✓ {} Tailscale DNS record: {} → {}", action, domain, ip).green()
    );
    Ok(true)
}

/// Create DNS A records for all domains in the Caddyfile
pub async fn create_caddy_dns_records(
    api_url: &str,
    domains: &[String],
    caddy_server: &str,
    api_key: &str,
) -> Result<()> {
    println!("{}", "Creating Tailscale DNS A records...".yellow());

    // Get Tailscale IP for Caddy server
    let caddy_tailscale_ip = match get_device_ip(api_url, caddy_server, api_key).await {
        Ok(Some(ip)) => ip,
        Ok(None) => {
            println!(
                "{}",
                format!(
                    "  ⚠ Could not find Tailscale IP for server: {}",
                    caddy_server
                )
                .yellow()
            );
            println!("{}", "  Skipping Tailscale DNS record creation".yellow());
            return Ok(());
        }
        Err(e) => {
            println!(
                "{}",
                format!("  ⚠ Failed to get Tailscale IP: {}", e).yellow()
            );
            return Ok(());
        }
    };

    println!(
        "{}",
        format!(
            "  Found Tailscale IP for {}: {}",
            caddy_server, caddy_tailscale_ip
        )
        .cyan()
    );

    let mut created = 0;
    let mut skipped = 0;
    let mut errors = 0;

    for domain in domains {
        match create_dns_record(api_url, domain, &caddy_tailscale_ip, api_key).await {
            Ok(true) => created += 1,
            Ok(false) => skipped += 1, // Already exists
            Err(e) => {
                println!(
                    "{}",
                    format!(
                        "  ⚠ Failed to create Tailscale DNS record for {}: {}",
                        domain, e
                    )
                    .yellow()
                );
                errors += 1;
            }
        }
    }

    println!(
        "{}",
        format!(
            "  Tailscale DNS records: {} created, {} already exist, {} errors",
            created, skipped, errors
        )
        .cyan()
    );

    Ok(())
}

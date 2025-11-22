// Cloudflare DNS record management
use super::api::{get_zone_id, record_exists};
use anyhow::{Context, Result};
use colored::*;
use reqwest::Client;

/// Create or update a DNS A record in Cloudflare
pub async fn create_dns_record(domain: &str, ip: &str, api_token: &str) -> Result<bool> {
    // Get zone ID
    let zone_id = get_zone_id(domain, api_token).await?;

    // Check if record already exists
    if let Ok(Some(existing_ip)) = record_exists(&zone_id, domain, api_token).await {
        if existing_ip == ip {
            println!(
                "{}",
                format!("  ✓ DNS record {} → {} already exists", domain, ip).green()
            );
            return Ok(false); // Record exists with correct IP
        } else {
            println!(
                "{}",
                format!(
                    "  ⚠ DNS record {} exists with different IP: {} (updating to {})",
                    domain, existing_ip, ip
                )
                .yellow()
            );
            // We'll update it below
        }
    }

    // Extract subdomain for the record name
    let root_domain = domain
        .split('.')
        .rev()
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join(".");
    let record_name = if domain == root_domain {
        "@".to_string()
    } else {
        domain
            .strip_suffix(&format!(".{}", root_domain))
            .unwrap_or(domain)
            .to_string()
    };

    let client = Client::new();
    let url = format!(
        "https://api.cloudflare.com/client/v4/zones/{}/dns_records",
        zone_id
    );

    // Check if we need to update or create
    let check_url = format!(
        "https://api.cloudflare.com/client/v4/zones/{}/dns_records",
        zone_id
    );
    let check_response = client
        .get(&check_url)
        .header("Authorization", format!("Bearer {}", api_token))
        .header("Content-Type", "application/json")
        .query(&[("type", "A"), ("name", domain)])
        .send()
        .await?;

    let mut is_update = false;
    let mut record_id = None;

    if check_response.status().is_success() {
        let check_result: serde_json::Value = check_response.json().await?;
        if let Some(records) = check_result.get("result").and_then(|r| r.as_array()) {
            if let Some(record) = records.first() {
                if let Some(id) = record.get("id").and_then(|i| i.as_str()) {
                    is_update = true;
                    record_id = Some(id.to_string());
                }
            }
        }
    }

    let payload = serde_json::json!({
        "type": "A",
        "name": record_name,
        "content": ip,
        "ttl": 300, // 5 minutes TTL
        "proxied": false // Don't proxy through Cloudflare (needed for local access)
    });

    let response = if is_update {
        let update_url = format!(
            "https://api.cloudflare.com/client/v4/zones/{}/dns_records/{}",
            zone_id,
            record_id.unwrap()
        );
        client
            .put(&update_url)
            .header("Authorization", format!("Bearer {}", api_token))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .context("Failed to update Cloudflare DNS record")?
    } else {
        client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_token))
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await
            .context("Failed to create Cloudflare DNS record")?
    };

    let status = response.status();
    if !status.is_success() {
        let error_text = response.text().await.unwrap_or_default();
        anyhow::bail!("Cloudflare API error (status {}): {}", status, error_text);
    }

    let result: serde_json::Value = response
        .json()
        .await
        .context("Failed to parse Cloudflare API response")?;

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
            anyhow::bail!("Cloudflare API error: {}", errors);
        }
    }

    let action = if is_update { "Updated" } else { "Created" };
    println!(
        "{}",
        format!("  ✓ {} DNS record: {} → {}", action, domain, ip).green()
    );
    Ok(true)
}

/// Create DNS A records for all domains in the Caddyfile
pub async fn create_caddy_dns_records(
    domains: &[String],
    caddy_ip: &str,
    api_token: &str,
) -> Result<()> {
    println!("{}", "Creating Cloudflare DNS A records...".yellow());

    let mut created = 0;
    let mut skipped = 0;
    let mut errors = 0;

    for domain in domains {
        println!(
            "{}",
            format!("  Creating DNS record: {} → {}", domain, caddy_ip).cyan()
        );
        match create_dns_record(domain, caddy_ip, api_token).await {
            Ok(true) => {
                created += 1;
                println!(
                    "{}",
                    format!("    ✓ Created: {} → {}", domain, caddy_ip).green()
                );
            }
            Ok(false) => {
                skipped += 1; // Already exists
                println!(
                    "{}",
                    format!("    ⊘ Skipped: {} (already exists)", domain).cyan()
                );
            }
            Err(e) => {
                println!("{}", format!("    ✗ Failed: {} - {}", domain, e).red());
                errors += 1;
            }
        }
    }

    println!(
        "{}",
        format!(
            "  DNS records: {} created, {} already exist, {} errors",
            created, skipped, errors
        )
        .cyan()
    );

    Ok(())
}

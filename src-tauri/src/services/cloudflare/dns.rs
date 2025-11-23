// Cloudflare DNS record management
use super::client::CloudflareClient;
use anyhow::{Context, Result};
use colored::*;

/// Create or update a DNS A record in Cloudflare
pub async fn create_dns_record(domain: &str, ip: &str, api_token: &str) -> Result<bool> {
    let client = CloudflareClient::new(api_token.to_string());

    // Get zone ID
    let zone_id = client.get_zone_id(domain).await?;

    // Check if record already exists
    let records_result = client
        .list_dns_records(&zone_id, Some("A"), Some(domain))
        .await?;
    let empty_vec: Vec<serde_json::Value> = vec![];
    let records = records_result
        .get("result")
        .and_then(|r| r.as_array())
        .unwrap_or(&empty_vec);

    if let Some(record) = records.first() {
        if let Some(existing_ip) = record.get("content").and_then(|c| c.as_str()) {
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

    // Check if we need to update or create
    let mut is_update = false;
    let mut record_id = None;

            if let Some(record) = records.first() {
                if let Some(id) = record.get("id").and_then(|i| i.as_str()) {
                    is_update = true;
                    record_id = Some(id.to_string());
        }
    }

    let payload = serde_json::json!({
        "type": "A",
        "name": record_name,
        "content": ip,
        "ttl": 300, // 5 minutes TTL
        "proxied": false // Don't proxy through Cloudflare (needed for local access)
    });

    if is_update {
        client
            .update_dns_record(&zone_id, &record_id.unwrap(), &payload)
            .await
            .context("Failed to update Cloudflare DNS record")?;
    } else {
        client
            .create_dns_record(&zone_id, &payload)
            .await
            .context("Failed to create Cloudflare DNS record")?;
    }

    // Result is already checked by client methods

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

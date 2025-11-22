// Cloudflare API utilities
use anyhow::{Context, Result};
use reqwest::Client;
use std::env;

/// Get Cloudflare API token from 1Password or environment variables
/// Priority: 1Password field CF_DNS_API_TOKEN > Environment variable CF_DNS_API_TOKEN
pub fn get_cloudflare_token() -> Option<String> {
    use crate::config::get_1password_field;

    // Try 1Password first
    if let Some(token) = get_1password_field("CF_DNS_API_TOKEN") {
        return Some(token);
    }

    // Fall back to environment variable
    env::var("CF_DNS_API_TOKEN").ok()
}

/// Get Cloudflare zone ID for a domain
pub async fn get_zone_id(domain: &str, api_token: &str) -> Result<String> {
    let client = Client::new();
    let url = "https://api.cloudflare.com/client/v4/zones";

    // Extract root domain (e.g., "scottkey.me" from "subdomain.scottkey.me")
    let root_domain = domain
        .split('.')
        .rev()
        .take(2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join(".");

    let response = client
        .get(url)
        .header("Authorization", format!("Bearer {}", api_token))
        .header("Content-Type", "application/json")
        .query(&[("name", &root_domain)])
        .send()
        .await
        .context("Failed to query Cloudflare API")?;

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

    let zones = result
        .get("result")
        .and_then(|r| r.as_array())
        .context("No zones in Cloudflare API response")?;

    if zones.is_empty() {
        anyhow::bail!(
            "No Cloudflare zone found for domain: {}. Make sure the domain is added to your Cloudflare account.",
            root_domain
        );
    }

    let zone_id = zones[0]
        .get("id")
        .and_then(|id| id.as_str())
        .context("Zone ID not found in response")?;

    Ok(zone_id.to_string())
}

/// Check if a DNS A record already exists
pub(crate) async fn record_exists(
    zone_id: &str,
    domain: &str,
    api_token: &str,
) -> Result<Option<String>> {
    let client = Client::new();
    let url = format!(
        "https://api.cloudflare.com/client/v4/zones/{}/dns_records",
        zone_id
    );

    let response = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", api_token))
        .header("Content-Type", "application/json")
        .query(&[("type", "A"), ("name", domain)])
        .send()
        .await
        .context("Failed to query Cloudflare DNS records")?;

    if !response.status().is_success() {
        return Ok(None);
    }

    let result: serde_json::Value = response
        .json()
        .await
        .context("Failed to parse Cloudflare API response")?;

    if let Some(success) = result.get("success").and_then(|s| s.as_bool()) {
        if !success {
            return Ok(None);
        }
    }

    let empty_vec: Vec<serde_json::Value> = vec![];
    let records = result
        .get("result")
        .and_then(|r| r.as_array())
        .unwrap_or(&empty_vec);

    if let Some(record) = records.first() {
        if let Some(content) = record.get("content").and_then(|c| c.as_str()) {
            return Ok(Some(content.to_string()));
        }
    }

    Ok(None)
}

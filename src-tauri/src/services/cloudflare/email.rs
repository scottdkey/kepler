// Cloudflare email forwarding configuration
use super::client::CloudflareClient;
use anyhow::{Context, Result};
use colored::*;
use reqwest::Client;

/// Configure email forwarding for a domain using Cloudflare Email Routing
pub async fn configure_email_forwarding(
    domain: &str,
    forwarding_email: &str,
    api_token: &str,
) -> Result<()> {
    println!(
        "{}",
        format!("  Configuring email forwarding for {}...", domain).cyan()
    );

    // Get zone ID
    let client = CloudflareClient::new(api_token.to_string());
    let zone_id = client.get_zone_id(domain).await?;

    let client = Client::new();

    // Step 1: Enable email routing for the zone
    println!("{}", "  Enabling email routing...".cyan());
    let enable_url = format!(
        "https://api.cloudflare.com/client/v4/zones/{}/email/routing/enable",
        zone_id
    );
    let enable_response = client
        .post(&enable_url)
        .header("Authorization", format!("Bearer {}", api_token))
        .header("Content-Type", "application/json")
        .send()
        .await
        .context("Failed to enable email routing")?;

    if !enable_response.status().is_success() {
        let error_text = enable_response.text().await.unwrap_or_default();
        // If already enabled, that's fine
        if !error_text.contains("already enabled") {
            eprintln!(
                "{}",
                format!("  ⚠ Could not enable email routing: {}", error_text).yellow()
            );
            // If authentication error, return error to trigger fallback
            if error_text.contains("Authentication error") || error_text.contains("code\":10000") {
                return Err(anyhow::anyhow!(
                    "Email forwarding authentication failed: {}",
                    error_text
                ));
            }
        }
    } else {
        println!("{}", "  ✓ Email routing enabled".green());
    }

    // Step 2: Verify/add destination address
    println!("{}", "  Verifying destination email address...".cyan());
    let verify_url = format!(
        "https://api.cloudflare.com/client/v4/zones/{}/email/routing/addresses",
        zone_id
    );

    // Check if address already exists
    let list_response = client
        .get(&verify_url)
        .header("Authorization", format!("Bearer {}", api_token))
        .send()
        .await
        .context("Failed to list email addresses")?;

    let addresses_exist = if list_response.status().is_success() {
        let addresses_json: serde_json::Value = list_response
            .json()
            .await
            .context("Failed to parse addresses response")?;
        if let Some(results) = addresses_json.get("result").and_then(|r| r.as_array()) {
            results.iter().any(|addr| {
                addr.get("email")
                    .and_then(|e| e.as_str())
                    .map(|e| e == forwarding_email)
                    .unwrap_or(false)
            })
        } else {
            false
        }
    } else {
        false
    };

    if !addresses_exist {
        // Add destination address
        let add_address_payload = serde_json::json!({
            "email": forwarding_email
        });

        let add_response = client
            .post(&verify_url)
            .header("Authorization", format!("Bearer {}", api_token))
            .header("Content-Type", "application/json")
            .json(&add_address_payload)
            .send()
            .await
            .context("Failed to add email address")?;

        if add_response.status().is_success() {
            println!(
                "{}",
                format!("  ✓ Destination address {} added", forwarding_email).green()
            );
            println!(
                "{}",
                "  📧 Check your email for a verification link from Cloudflare".yellow()
            );
        } else {
            let error_text = add_response.text().await.unwrap_or_default();
            eprintln!(
                "{}",
                format!("  ⚠ Could not add destination address: {}", error_text).yellow()
            );
            // If authentication error, return error to trigger fallback
            if error_text.contains("Authentication error")
                || error_text.contains("code\":10000")
                || error_text.contains("POST method not allowed")
            {
                return Err(anyhow::anyhow!(
                    "Email forwarding authentication failed: {}",
                    error_text
                ));
            }
        }
    } else {
        println!(
            "{}",
            format!(
                "  ✓ Destination address {} already exists",
                forwarding_email
            )
            .green()
        );
    }

    // Step 3: Create catch-all forwarding rule
    println!("{}", "  Creating catch-all forwarding rule...".cyan());
    let rules_url = format!(
        "https://api.cloudflare.com/client/v4/zones/{}/email/routing/rules",
        zone_id
    );

    // Check if catch-all rule already exists
    let list_rules_response = client
        .get(&rules_url)
        .header("Authorization", format!("Bearer {}", api_token))
        .send()
        .await
        .context("Failed to list email rules")?;

    let catch_all_exists = if list_rules_response.status().is_success() {
        let rules_json: serde_json::Value = list_rules_response
            .json()
            .await
            .context("Failed to parse rules response")?;
        if let Some(results) = rules_json.get("result").and_then(|r| r.as_array()) {
            results.iter().any(|rule| {
                rule.get("name")
                    .and_then(|n| n.as_str())
                    .map(|n| n.contains("catch-all") || n.contains("Catch-all"))
                    .unwrap_or(false)
            })
        } else {
            false
        }
    } else {
        false
    };

    if !catch_all_exists {
        // Create catch-all rule (forwards all emails to @domain to forwarding_email)
        let catch_all_rule = serde_json::json!({
            "name": "Catch-all to real email",
            "enabled": true,
            "matchers": [
                {
                    "type": "all"
                }
            ],
            "actions": [
                {
                    "type": "forward",
                    "value": [forwarding_email]
                }
            ]
        });

        let create_rule_response = client
            .post(&rules_url)
            .header("Authorization", format!("Bearer {}", api_token))
            .header("Content-Type", "application/json")
            .json(&catch_all_rule)
            .send()
            .await
            .context("Failed to create email forwarding rule")?;

        if create_rule_response.status().is_success() {
            println!("{}", "  ✓ Catch-all forwarding rule created".green());
            println!(
                "{}",
                format!(
                    "  All emails to *@{} will forward to {}",
                    domain, forwarding_email
                )
                .cyan()
            );
        } else {
            let error_text = create_rule_response.text().await.unwrap_or_default();
            eprintln!(
                "{}",
                format!("  ⚠ Could not create forwarding rule: {}", error_text).yellow()
            );
            // If authentication error, return error to trigger fallback
            if error_text.contains("Authentication error") || error_text.contains("code\":10000") {
                return Err(anyhow::anyhow!(
                    "Email forwarding authentication failed: {}",
                    error_text
                ));
            }
        }
    } else {
        println!("{}", "  ✓ Catch-all forwarding rule already exists".green());
    }

    Ok(())
}

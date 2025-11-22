use anyhow::{Context, Result};
use reqwest::Client;

/// Get Tailscale devices and their IPs
pub async fn get_devices(api_url: &str, api_key: &str) -> Result<serde_json::Value> {
    let client = Client::new();
    let url = format!("{}/api/v2/device", api_url);

    let response = client
        .get(url)
        .header("Authorization", format!("Bearer {}", api_key))
        .send()
        .await
        .context("Failed to query Tailscale API")?;

    let status = response.status();
    if !status.is_success() {
        let error_text = response.text().await.unwrap_or_default();
        anyhow::bail!("Tailscale API error (status {}): {}", status, error_text);
    }

    let result: serde_json::Value = response
        .json()
        .await
        .context("Failed to parse Tailscale API response")?;

    Ok(result)
}

/// Get tailnet name from API key or devices endpoint
pub async fn get_tailnet_name(_api_key: &str) -> Result<String> {
    // Try to get tailnet name from environment variable
    if let Ok(tailnet) = std::env::var("TAILNET_NAME") {
        return Ok(tailnet);
    }

    // Try to extract from API key (format: tskey-xxx-...)
    // The tailnet name is typically in the API key or can be inferred
    // For now, return an error to force user to set TAILNET_NAME
    anyhow::bail!(
        "TAILNET_NAME environment variable is required. Set it to your Tailscale tailnet name (e.g., 'your-org'). You can find it in the Tailscale admin console URL: https://login.tailscale.com/admin/machines"
    );
}

/// Get Tailscale IP for a device by hostname
pub async fn get_device_ip(api_url: &str, hostname: &str, api_key: &str) -> Result<Option<String>> {
    let devices = get_devices(api_url, api_key).await?;

    if let Some(devices_array) = devices.get("devices").and_then(|d| d.as_array()) {
        for device in devices_array {
            if let Some(name) = device.get("name").and_then(|n| n.as_str()) {
                // Match hostname exactly, or as a prefix (e.g., "maple" matches "maple" or "maple.example.com")
                let name_lower = name.to_lowercase();
                let hostname_lower = hostname.to_lowercase();

                if name_lower == hostname_lower
                    || name_lower.starts_with(&format!("{}.", hostname_lower))
                    || name_lower.ends_with(&format!(".{}", hostname_lower))
                {
                    if let Some(addresses) = device.get("addresses").and_then(|a| a.as_array()) {
                        // Find IPv4 address (starts with 100.)
                        for addr in addresses {
                            if let Some(ip) = addr.as_str() {
                                if ip.starts_with("100.") {
                                    return Ok(Some(ip.to_string()));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // If not found, print available device names for debugging
    if let Some(devices_array) = devices.get("devices").and_then(|d| d.as_array()) {
        let device_names: Vec<String> = devices_array
            .iter()
            .filter_map(|d| {
                d.get("name")
                    .and_then(|n| n.as_str())
                    .map(|s| s.to_string())
            })
            .collect();
        eprintln!("  Available Tailscale devices: {}", device_names.join(", "));
    }

    Ok(None)
}

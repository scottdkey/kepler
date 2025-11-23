// Cloudflare API client wrapper using generated client
use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::Value;
use std::env;

const BASE_URL: &str = "https://api.cloudflare.com/client/v4";

/// Cloudflare API client with authentication
pub struct CloudflareClient {
    client: Client,
    api_token: String,
    base_url: String,
}

impl CloudflareClient {
    /// Create a new Cloudflare client with API token
    pub fn new(api_token: String) -> Self {
        Self {
            client: Client::new(),
            api_token,
            base_url: BASE_URL.to_string(),
        }
    }

    /// Get the API token (for CloudflareService compatibility)
    pub fn api_token(&self) -> &str {
        &self.api_token
    }

    /// Get API token from 1Password or environment variables
    pub fn from_env() -> Option<Self> {
        use crate::config::get_1password_field;

        // Try 1Password first
        if let Some(token) = get_1password_field("CF_DNS_API_TOKEN") {
            return Some(Self::new(token));
        }

        // Fall back to environment variable
        env::var("CF_DNS_API_TOKEN").ok().map(Self::new)
    }

    /// Get authenticated request builder
    fn authenticated_request(&self, method: reqwest::Method, url: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, url)
            .header("Authorization", format!("Bearer {}", self.api_token))
            .header("Content-Type", "application/json")
    }

    /// List zones (with optional name filter)
    pub async fn list_zones(&self, name: Option<&str>) -> Result<Value> {
        let mut url = format!("{}/zones", self.base_url);
        if let Some(name) = name {
            url = format!(
                "{}?name={}",
                url,
                url::form_urlencoded::byte_serialize(name.as_bytes()).collect::<String>()
            );
        }

        let response = self
            .authenticated_request(reqwest::Method::GET, &url)
            .send()
            .await
            .context("Failed to query Cloudflare API")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Cloudflare API error (status {}): {}", status, error_text);
        }

        let result: Value = response
            .json()
            .await
            .context("Failed to parse Cloudflare API response")?;

        Self::check_api_response(&result)?;
        Ok(result)
    }

    /// Get zone ID for a domain
    pub async fn get_zone_id(&self, domain: &str) -> Result<String> {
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

        let result = self.list_zones(Some(&root_domain)).await?;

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

    /// List DNS records for a zone
    pub async fn list_dns_records(
        &self,
        zone_id: &str,
        record_type: Option<&str>,
        name: Option<&str>,
    ) -> Result<Value> {
        let mut url = format!("{}/zones/{}/dns_records", self.base_url, zone_id);
        let mut query_params = Vec::new();
        if let Some(record_type) = record_type {
            query_params.push(format!(
                "type={}",
                url::form_urlencoded::byte_serialize(record_type.as_bytes()).collect::<String>()
            ));
        }
        if let Some(name) = name {
            query_params.push(format!(
                "name={}",
                url::form_urlencoded::byte_serialize(name.as_bytes()).collect::<String>()
            ));
        }
        if !query_params.is_empty() {
            url = format!("{}?{}", url, query_params.join("&"));
        }

        let response = self
            .authenticated_request(reqwest::Method::GET, &url)
            .send()
            .await
            .context("Failed to query Cloudflare DNS records")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Cloudflare API error (status {}): {}", status, error_text);
        }

        let result: Value = response
            .json()
            .await
            .context("Failed to parse Cloudflare API response")?;

        Self::check_api_response(&result)?;
        Ok(result)
    }

    /// Create a DNS record
    pub async fn create_dns_record(&self, zone_id: &str, payload: &Value) -> Result<Value> {
        let url = format!("{}/zones/{}/dns_records", self.base_url, zone_id);

        let response = self
            .authenticated_request(reqwest::Method::POST, &url)
            .json(payload)
            .send()
            .await
            .context("Failed to create Cloudflare DNS record")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Cloudflare API error (status {}): {}", status, error_text);
        }

        let result: Value = response
            .json()
            .await
            .context("Failed to parse Cloudflare API response")?;

        Self::check_api_response(&result)?;
        Ok(result)
    }

    /// Update a DNS record
    pub async fn update_dns_record(
        &self,
        zone_id: &str,
        record_id: &str,
        payload: &Value,
    ) -> Result<Value> {
        let url = format!(
            "{}/zones/{}/dns_records/{}",
            self.base_url, zone_id, record_id
        );

        let response = self
            .authenticated_request(reqwest::Method::PUT, &url)
            .json(payload)
            .send()
            .await
            .context("Failed to update Cloudflare DNS record")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Cloudflare API error (status {}): {}", status, error_text);
        }

        let result: Value = response
            .json()
            .await
            .context("Failed to parse Cloudflare API response")?;

        Self::check_api_response(&result)?;
        Ok(result)
    }

    /// Check API response for errors
    fn check_api_response(result: &Value) -> Result<()> {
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
        Ok(())
    }
}

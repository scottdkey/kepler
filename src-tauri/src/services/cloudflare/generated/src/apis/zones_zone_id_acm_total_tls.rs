// API module for path: /zones/{zone_id}/acm/total_tls

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn total_tls_total_tls_settings_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/acm/total_tls");
    client.get(&url).send().await?.json().await
}

pub async fn total_tls_enable_or_disable_total_tls(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/acm/total_tls");
    client.post(&url).send().await?.json().await
}


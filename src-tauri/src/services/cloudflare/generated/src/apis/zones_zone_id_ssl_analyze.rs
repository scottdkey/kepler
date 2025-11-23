// API module for path: /zones/{zone_id}/ssl/analyze

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn analyze_certificate_analyze_certificate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/ssl/analyze");
    client.post(&url).send().await?.json().await
}


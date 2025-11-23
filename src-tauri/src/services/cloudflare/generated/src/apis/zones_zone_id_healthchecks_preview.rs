// API module for path: /zones/{zone_id}/healthchecks/preview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn health_checks_create_preview_health_check(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/healthchecks/preview");
    client.post(&url).send().await?.json().await
}


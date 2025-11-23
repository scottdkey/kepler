// API module for path: /zones/{zone_id}/token_validation/rules/preview

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn token_validation_rules_preview(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/rules/preview");
    client.post(&url).send().await?.json().await
}


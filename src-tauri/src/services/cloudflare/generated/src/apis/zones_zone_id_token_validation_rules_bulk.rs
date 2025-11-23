// API module for path: /zones/{zone_id}/token_validation/rules/bulk

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn token_validation_rules_bulk_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/rules/bulk");
    client.post(&url).send().await?.json().await
}

pub async fn token_validation_rules_bulk_edit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/rules/bulk");
    client.patch(&url).send().await?.json().await
}


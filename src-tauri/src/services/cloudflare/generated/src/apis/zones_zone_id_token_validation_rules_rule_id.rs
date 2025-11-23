// API module for path: /zones/{zone_id}/token_validation/rules/{rule_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn token_validation_rules_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/rules/{rule_id}");
    client.get(&url).send().await?.json().await
}

pub async fn token_validation_rules_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/rules/{rule_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn token_validation_rules_edit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/rules/{rule_id}");
    client.patch(&url).send().await?.json().await
}


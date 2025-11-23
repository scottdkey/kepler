// API module for path: /zones/{zone_id}/token_validation/config

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn token_validation_config_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/config");
    client.get(&url).send().await?.json().await
}

pub async fn token_validation_config_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/config");
    client.post(&url).send().await?.json().await
}


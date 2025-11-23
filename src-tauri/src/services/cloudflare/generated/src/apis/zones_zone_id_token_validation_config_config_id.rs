// API module for path: /zones/{zone_id}/token_validation/config/{config_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn token_validation_config_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/config/{config_id}");
    client.get(&url).send().await?.json().await
}

pub async fn token_validation_config_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/config/{config_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn token_validation_config_edit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/config/{config_id}");
    client.patch(&url).send().await?.json().await
}


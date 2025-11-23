// API module for path: /zones/{zone_id}/token_validation/config/{config_id}/credentials

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn token_validation_config_credentials_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/token_validation/config/{config_id}/credentials");
    client.put(&url).send().await?.json().await
}


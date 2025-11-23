// API module for path: /zones/{zone_id}/api_gateway/settings/schema_validation

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_schema_validation_retrieve_zone_level_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/settings/schema_validation");
    client.get(&url).send().await?.json().await
}

pub async fn api_shield_schema_validation_update_zone_level_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/settings/schema_validation");
    client.put(&url).send().await?.json().await
}

pub async fn api_shield_schema_validation_patch_zone_level_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/settings/schema_validation");
    client.patch(&url).send().await?.json().await
}


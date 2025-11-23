// API module for path: /zones/{zone_id}/schema_validation/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn schema_validation_get_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/settings");
    client.get(&url).send().await?.json().await
}

pub async fn schema_validation_update_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/settings");
    client.put(&url).send().await?.json().await
}

pub async fn schema_validation_edit_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/schema_validation/settings");
    client.patch(&url).send().await?.json().await
}


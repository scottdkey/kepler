// API module for path: /zones/{zone_id}/smart_shield

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn smart_shield_get_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/smart_shield");
    client.get(&url).send().await?.json().await
}

pub async fn smart_shield_patch_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/smart_shield");
    client.patch(&url).send().await?.json().await
}


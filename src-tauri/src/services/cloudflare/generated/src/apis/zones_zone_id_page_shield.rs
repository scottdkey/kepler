// API module for path: /zones/{zone_id}/page_shield

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn page_shield_get_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield");
    client.get(&url).send().await?.json().await
}

pub async fn page_shield_update_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/page_shield");
    client.put(&url).send().await?.json().await
}


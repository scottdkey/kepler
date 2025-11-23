// API module for path: /zones/{zone_id}/cache/origin_post_quantum_encryption

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_cache_settings_get_origin_post_quantum_encryption_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/origin_post_quantum_encryption");
    client.get(&url).send().await?.json().await
}

pub async fn zone_cache_settings_change_origin_post_quantum_encryption_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/origin_post_quantum_encryption");
    client.put(&url).send().await?.json().await
}


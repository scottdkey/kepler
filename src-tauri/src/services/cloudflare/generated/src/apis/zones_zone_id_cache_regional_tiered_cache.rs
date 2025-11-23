// API module for path: /zones/{zone_id}/cache/regional_tiered_cache

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_cache_settings_get_regional_tiered_cache_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/regional_tiered_cache");
    client.get(&url).send().await?.json().await
}

pub async fn zone_cache_settings_change_regional_tiered_cache_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/regional_tiered_cache");
    client.patch(&url).send().await?.json().await
}


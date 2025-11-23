// API module for path: /zones/{zone_id}/cache/cache_reserve_clear

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_cache_settings_get_cache_reserve_clear(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/cache_reserve_clear");
    client.get(&url).send().await?.json().await
}

pub async fn zone_cache_settings_start_cache_reserve_clear(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/cache_reserve_clear");
    client.post(&url).send().await?.json().await
}


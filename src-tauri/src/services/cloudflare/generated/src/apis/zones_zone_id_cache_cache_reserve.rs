// API module for path: /zones/{zone_id}/cache/cache_reserve

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_cache_settings_get_cache_reserve_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/cache_reserve");
    client.get(&url).send().await?.json().await
}

pub async fn zone_cache_settings_change_cache_reserve_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/cache_reserve");
    client.patch(&url).send().await?.json().await
}


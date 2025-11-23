// API module for path: /zones/{zone_id}/cache/variants

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zone_cache_settings_get_variants_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/variants");
    client.get(&url).send().await?.json().await
}

pub async fn zone_cache_settings_delete_variants_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/variants");
    client.delete(&url).send().await?.json().await
}

pub async fn zone_cache_settings_change_variants_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/variants");
    client.patch(&url).send().await?.json().await
}


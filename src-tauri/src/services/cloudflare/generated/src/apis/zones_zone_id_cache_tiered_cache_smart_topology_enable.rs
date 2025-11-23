// API module for path: /zones/{zone_id}/cache/tiered_cache_smart_topology_enable

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn smart_tiered_cache_get_smart_tiered_cache_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/tiered_cache_smart_topology_enable");
    client.get(&url).send().await?.json().await
}

pub async fn smart_tiered_cache_delete_smart_tiered_cache_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/tiered_cache_smart_topology_enable");
    client.delete(&url).send().await?.json().await
}

pub async fn smart_tiered_cache_patch_smart_tiered_cache_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/cache/tiered_cache_smart_topology_enable");
    client.patch(&url).send().await?.json().await
}


// API module for path: /zones/{zone_id}/argo/tiered_caching

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn tiered_caching_get_tiered_caching_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/argo/tiered_caching");
    client.get(&url).send().await?.json().await
}

pub async fn tiered_caching_patch_tiered_caching_setting(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/argo/tiered_caching");
    client.patch(&url).send().await?.json().await
}


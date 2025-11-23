// API module for path: /zones/{zone_id}/api_gateway/discovery/operations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_api_discovery_retrieve_discovered_operations_on_a_zone(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/discovery/operations");
    client.get(&url).send().await?.json().await
}

pub async fn api_shield_api_patch_discovered_operations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/discovery/operations");
    client.patch(&url).send().await?.json().await
}


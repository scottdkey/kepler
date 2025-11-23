// API module for path: /zones/{zone_id}/api_gateway/discovery/operations/{operation_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_api_patch_discovered_operation(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/discovery/operations/{operation_id}");
    client.patch(&url).send().await?.json().await
}


// API module for path: /zones/{zone_id}/api_gateway/operations/item

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_endpoint_management_add_operation_to_a_zone(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/operations/item");
    client.post(&url).send().await?.json().await
}


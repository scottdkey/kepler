// API module for path: /zones/{zone_id}/api_gateway/schemas

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_endpoint_management_retrieve_operations_and_features_as_open_api_schemas(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/schemas");
    client.get(&url).send().await?.json().await
}


// API module for path: /zones/{zone_id}/api_gateway/operations/{operation_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_endpoint_management_retrieve_information_about_an_operation(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/operations/{operation_id}");
    client.get(&url).send().await?.json().await
}

pub async fn api_shield_endpoint_management_delete_an_operation(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/operations/{operation_id}");
    client.delete(&url).send().await?.json().await
}


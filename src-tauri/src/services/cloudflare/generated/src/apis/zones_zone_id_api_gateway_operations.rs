// API module for path: /zones/{zone_id}/api_gateway/operations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn api_shield_endpoint_management_retrieve_information_about_all_operations_on_a_zone(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/operations");
    client.get(&url).send().await?.json().await
}

pub async fn api_shield_endpoint_management_add_operations_to_a_zone(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/operations");
    client.post(&url).send().await?.json().await
}

pub async fn api_shield_endpoint_management_delete_multiple_operations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones/{zone_id}/api_gateway/operations");
    client.delete(&url).send().await?.json().await
}


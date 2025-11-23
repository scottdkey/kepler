// API module for path: /accounts/{account_id}/gateway/locations/{location_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_locations_zero_trust_gateway_location_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/locations/{location_id}");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_locations_update_zero_trust_gateway_location(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/locations/{location_id}");
    client.put(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_locations_delete_zero_trust_gateway_location(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/locations/{location_id}");
    client.delete(&url).send().await?.json().await
}


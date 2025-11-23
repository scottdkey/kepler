// API module for path: /accounts/{account_id}/gateway/locations

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_gateway_locations_list_zero_trust_gateway_locations(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/locations");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_gateway_locations_create_zero_trust_gateway_location(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/locations");
    client.post(&url).send().await?.json().await
}


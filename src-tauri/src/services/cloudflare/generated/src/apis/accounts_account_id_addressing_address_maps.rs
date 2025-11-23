// API module for path: /accounts/{account_id}/addressing/address_maps

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_address_maps_list_address_maps(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/address_maps");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_address_maps_create_address_map(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/address_maps");
    client.post(&url).send().await?.json().await
}


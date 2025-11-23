// API module for path: /accounts/{account_id}/addressing/address_maps/{address_map_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_address_maps_address_map_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/address_maps/{address_map_id}");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_address_maps_delete_address_map(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/address_maps/{address_map_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn ip_address_management_address_maps_update_address_map(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/address_maps/{address_map_id}");
    client.patch(&url).send().await?.json().await
}


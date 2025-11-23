// API module for path: /accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ip_address_management_dynamic_advertisement_get_advertisement_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/status");
    client.get(&url).send().await?.json().await
}

pub async fn ip_address_management_dynamic_advertisement_update_prefix_dynamic_advertisement_status(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/addressing/prefixes/{prefix_id}/bgp/status");
    client.patch(&url).send().await?.json().await
}


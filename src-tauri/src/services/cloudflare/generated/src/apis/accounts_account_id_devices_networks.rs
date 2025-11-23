// API module for path: /accounts/{account_id}/devices/networks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn device_managed_networks_list_device_managed_networks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/networks");
    client.get(&url).send().await?.json().await
}

pub async fn device_managed_networks_create_device_managed_network(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/networks");
    client.post(&url).send().await?.json().await
}


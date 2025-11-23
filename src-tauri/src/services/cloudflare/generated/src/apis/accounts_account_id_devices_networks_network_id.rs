// API module for path: /accounts/{account_id}/devices/networks/{network_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn device_managed_networks_device_managed_network_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/networks/{network_id}");
    client.get(&url).send().await?.json().await
}

pub async fn device_managed_networks_update_device_managed_network(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/networks/{network_id}");
    client.put(&url).send().await?.json().await
}

pub async fn device_managed_networks_delete_device_managed_network(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/networks/{network_id}");
    client.delete(&url).send().await?.json().await
}


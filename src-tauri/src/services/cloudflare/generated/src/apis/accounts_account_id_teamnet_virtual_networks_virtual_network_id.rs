// API module for path: /accounts/{account_id}/teamnet/virtual_networks/{virtual_network_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn tunnel_virtual_network_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/virtual_networks/{virtual_network_id}");
    client.get(&url).send().await?.json().await
}

pub async fn tunnel_virtual_network_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/virtual_networks/{virtual_network_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn tunnel_virtual_network_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/teamnet/virtual_networks/{virtual_network_id}");
    client.patch(&url).send().await?.json().await
}


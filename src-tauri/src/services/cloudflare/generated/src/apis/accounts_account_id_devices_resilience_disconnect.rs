// API module for path: /accounts/{account_id}/devices/resilience/disconnect

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_resilience_retrieve_global_warp_override(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/resilience/disconnect");
    client.get(&url).send().await?.json().await
}

pub async fn devices_resilience_set_global_warp_override(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/resilience/disconnect");
    client.post(&url).send().await?.json().await
}


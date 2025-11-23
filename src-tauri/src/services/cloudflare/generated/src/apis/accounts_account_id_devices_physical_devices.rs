// API module for path: /accounts/{account_id}/devices/physical-devices

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn list_devices(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/physical-devices");
    client.get(&url).send().await?.json().await
}


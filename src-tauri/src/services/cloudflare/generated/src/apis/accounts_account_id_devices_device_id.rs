// API module for path: /accounts/{account_id}/devices/{device_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_device_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/{device_id}");
    client.get(&url).send().await?.json().await
}


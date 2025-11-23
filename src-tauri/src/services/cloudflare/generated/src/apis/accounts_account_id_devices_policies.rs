// API module for path: /accounts/{account_id}/devices/policies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_list_device_settings_policies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policies");
    client.get(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/devices/{device_id}/override_codes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_list_admin_override_code_for_device(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/{device_id}/override_codes");
    client.get(&url).send().await?.json().await
}


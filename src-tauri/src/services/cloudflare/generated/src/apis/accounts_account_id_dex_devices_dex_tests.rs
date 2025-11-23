// API module for path: /accounts/{account_id}/dex/devices/dex_tests

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn device_dex_test_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/devices/dex_tests");
    client.get(&url).send().await?.json().await
}

pub async fn device_dex_test_create_device_dex_test(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/devices/dex_tests");
    client.post(&url).send().await?.json().await
}


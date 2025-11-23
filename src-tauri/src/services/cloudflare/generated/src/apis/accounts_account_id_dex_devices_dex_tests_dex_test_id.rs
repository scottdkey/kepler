// API module for path: /accounts/{account_id}/dex/devices/dex_tests/{dex_test_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn device_dex_test_get_device_dex_test(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/devices/dex_tests/{dex_test_id}");
    client.get(&url).send().await?.json().await
}

pub async fn device_dex_test_update_device_dex_test(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/devices/dex_tests/{dex_test_id}");
    client.put(&url).send().await?.json().await
}

pub async fn device_dex_test_delete_device_dex_test(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dex/devices/dex_tests/{dex_test_id}");
    client.delete(&url).send().await?.json().await
}


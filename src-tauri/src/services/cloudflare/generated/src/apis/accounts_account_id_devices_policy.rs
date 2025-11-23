// API module for path: /accounts/{account_id}/devices/policy

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_get_default_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy");
    client.get(&url).send().await?.json().await
}

pub async fn devices_create_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy");
    client.post(&url).send().await?.json().await
}

pub async fn devices_update_default_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy");
    client.patch(&url).send().await?.json().await
}


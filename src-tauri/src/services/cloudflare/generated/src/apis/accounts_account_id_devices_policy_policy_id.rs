// API module for path: /accounts/{account_id}/devices/policy/{policy_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn devices_get_device_settings_policy_by_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/{policy_id}");
    client.get(&url).send().await?.json().await
}

pub async fn devices_delete_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/{policy_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn devices_update_device_settings_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/policy/{policy_id}");
    client.patch(&url).send().await?.json().await
}


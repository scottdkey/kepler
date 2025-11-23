// API module for path: /accounts/{account_id}/devices/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_accounts_get_device_settings_for_zero_trust_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/settings");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_accounts_update_device_settings_for_the_zero_trust_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/settings");
    client.put(&url).send().await?.json().await
}

pub async fn zero_trust_accounts_delete_device_settings_for_zero_trust_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/settings");
    client.delete(&url).send().await?.json().await
}

pub async fn zero_trust_accounts_patch_device_settings_for_the_zero_trust_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/devices/settings");
    client.patch(&url).send().await?.json().await
}


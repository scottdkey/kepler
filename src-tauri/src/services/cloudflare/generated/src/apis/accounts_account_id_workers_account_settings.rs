// API module for path: /accounts/{account_id}/workers/account-settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_account_settings_fetch_worker_account_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/account-settings");
    client.get(&url).send().await?.json().await
}

pub async fn worker_account_settings_create_worker_account_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/account-settings");
    client.put(&url).send().await?.json().await
}


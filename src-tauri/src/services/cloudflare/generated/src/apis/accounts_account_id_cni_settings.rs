// API module for path: /accounts/{account_id}/cni/settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/settings");
    client.get(&url).send().await?.json().await
}

pub async fn update_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/cni/settings");
    client.put(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/zerotrust/connectivity_settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_accounts_get_connectivity_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zerotrust/connectivity_settings");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_accounts_patch_connectivity_settings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/zerotrust/connectivity_settings");
    client.patch(&url).send().await?.json().await
}


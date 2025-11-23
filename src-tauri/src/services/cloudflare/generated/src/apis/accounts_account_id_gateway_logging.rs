// API module for path: /accounts/{account_id}/gateway/logging

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_accounts_get_logging_settings_for_the_zero_trust_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/logging");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_accounts_update_logging_settings_for_the_zero_trust_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/logging");
    client.put(&url).send().await?.json().await
}


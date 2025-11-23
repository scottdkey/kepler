// API module for path: /accounts/{account_id}/gateway

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_accounts_get_zero_trust_account_information(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_accounts_create_zero_trust_account(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway");
    client.post(&url).send().await?.json().await
}


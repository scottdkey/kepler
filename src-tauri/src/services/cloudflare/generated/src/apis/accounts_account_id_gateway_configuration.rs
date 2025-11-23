// API module for path: /accounts/{account_id}/gateway/configuration

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zero_trust_accounts_get_zero_trust_account_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/configuration");
    client.get(&url).send().await?.json().await
}

pub async fn zero_trust_accounts_update_zero_trust_account_configuration.(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/configuration");
    client.put(&url).send().await?.json().await
}

pub async fn zero_trust_accounts_patch_zero_trust_account_configuration(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/gateway/configuration");
    client.patch(&url).send().await?.json().await
}


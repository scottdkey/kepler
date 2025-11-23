// API module for path: /accounts/{account_id}/infrastructure/targets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn infra_targets_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/infrastructure/targets");
    client.get(&url).send().await?.json().await
}

pub async fn infra_targets_post(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/infrastructure/targets");
    client.post(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/infrastructure/targets/{target_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn infra_targets_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/infrastructure/targets/{target_id}");
    client.get(&url).send().await?.json().await
}

pub async fn infra_targets_put(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/infrastructure/targets/{target_id}");
    client.put(&url).send().await?.json().await
}

pub async fn infra_targets_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/infrastructure/targets/{target_id}");
    client.delete(&url).send().await?.json().await
}


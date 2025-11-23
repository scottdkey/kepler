// API module for path: /accounts/{account_id}/infrastructure/targets/batch

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn infra_targets_put_batch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/infrastructure/targets/batch");
    client.put(&url).send().await?.json().await
}

pub async fn infra_targets_delete_batch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/infrastructure/targets/batch");
    client.delete(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/infrastructure/targets/batch_delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn infra_targets_delete_batch_post(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/infrastructure/targets/batch_delete");
    client.post(&url).send().await?.json().await
}


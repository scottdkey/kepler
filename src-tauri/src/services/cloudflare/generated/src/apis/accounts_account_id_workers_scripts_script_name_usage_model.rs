// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/usage-model

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_script_fetch_usage_model(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/usage-model");
    client.get(&url).send().await?.json().await
}

pub async fn worker_script_update_usage_model(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/usage-model");
    client.put(&url).send().await?.json().await
}


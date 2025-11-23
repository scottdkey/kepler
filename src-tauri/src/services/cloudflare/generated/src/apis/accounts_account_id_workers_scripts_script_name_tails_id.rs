// API module for path: /accounts/{account_id}/workers/scripts/{script_name}/tails/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn worker_tail_logs_delete_tail(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/scripts/{script_name}/tails/{id}");
    client.delete(&url).send().await?.json().await
}


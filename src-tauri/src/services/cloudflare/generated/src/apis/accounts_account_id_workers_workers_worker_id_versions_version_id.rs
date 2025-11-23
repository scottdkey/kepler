// API module for path: /accounts/{account_id}/workers/workers/{worker_id}/versions/{version_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getWorkerVersion(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers/{worker_id}/versions/{version_id}");
    client.get(&url).send().await?.json().await
}

pub async fn deleteWorkerVersion(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers/{worker_id}/versions/{version_id}");
    client.delete(&url).send().await?.json().await
}


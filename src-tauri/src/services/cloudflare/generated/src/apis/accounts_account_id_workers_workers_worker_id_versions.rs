// API module for path: /accounts/{account_id}/workers/workers/{worker_id}/versions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listWorkerVersions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers/{worker_id}/versions");
    client.get(&url).send().await?.json().await
}

pub async fn createWorkerVersion(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers/{worker_id}/versions");
    client.post(&url).send().await?.json().await
}


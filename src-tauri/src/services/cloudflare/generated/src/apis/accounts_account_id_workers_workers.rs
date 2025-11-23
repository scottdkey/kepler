// API module for path: /accounts/{account_id}/workers/workers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn listWorkers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers");
    client.get(&url).send().await?.json().await
}

pub async fn createWorker(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers");
    client.post(&url).send().await?.json().await
}


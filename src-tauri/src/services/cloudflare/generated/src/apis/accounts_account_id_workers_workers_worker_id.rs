// API module for path: /accounts/{account_id}/workers/workers/{worker_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getWorker(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers/{worker_id}");
    client.get(&url).send().await?.json().await
}

pub async fn updateWorker(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers/{worker_id}");
    client.put(&url).send().await?.json().await
}

pub async fn deleteWorker(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers/{worker_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn editWorker(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/workers/{worker_id}");
    client.patch(&url).send().await?.json().await
}


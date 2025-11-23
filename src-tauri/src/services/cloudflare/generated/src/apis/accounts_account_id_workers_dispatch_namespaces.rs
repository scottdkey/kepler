// API module for path: /accounts/{account_id}/workers/dispatch/namespaces

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn namespace_worker_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces");
    client.get(&url).send().await?.json().await
}

pub async fn namespace_worker_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/workers/dispatch/namespaces");
    client.post(&url).send().await?.json().await
}


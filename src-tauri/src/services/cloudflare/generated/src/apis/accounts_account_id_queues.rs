// API module for path: /accounts/{account_id}/queues

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn queues_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues");
    client.get(&url).send().await?.json().await
}

pub async fn queues_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues");
    client.post(&url).send().await?.json().await
}


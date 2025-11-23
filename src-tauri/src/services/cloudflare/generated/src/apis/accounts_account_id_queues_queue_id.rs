// API module for path: /accounts/{account_id}/queues/{queue_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn queues_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}");
    client.get(&url).send().await?.json().await
}

pub async fn queues_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}");
    client.put(&url).send().await?.json().await
}

pub async fn queues_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn queues_update_partial(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}");
    client.patch(&url).send().await?.json().await
}


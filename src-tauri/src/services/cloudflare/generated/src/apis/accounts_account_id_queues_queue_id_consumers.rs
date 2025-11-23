// API module for path: /accounts/{account_id}/queues/{queue_id}/consumers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn queues_list_consumers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}/consumers");
    client.get(&url).send().await?.json().await
}

pub async fn queues_create_consumer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}/consumers");
    client.post(&url).send().await?.json().await
}


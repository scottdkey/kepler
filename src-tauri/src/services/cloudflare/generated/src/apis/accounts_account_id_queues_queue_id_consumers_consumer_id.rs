// API module for path: /accounts/{account_id}/queues/{queue_id}/consumers/{consumer_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn queues_get_consumer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}/consumers/{consumer_id}");
    client.get(&url).send().await?.json().await
}

pub async fn queues_update_consumer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}/consumers/{consumer_id}");
    client.put(&url).send().await?.json().await
}

pub async fn queues_delete_consumer(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}/consumers/{consumer_id}");
    client.delete(&url).send().await?.json().await
}


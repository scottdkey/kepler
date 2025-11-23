// API module for path: /accounts/{account_id}/queues/{queue_id}/messages/batch

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn queues_push_messages(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}/messages/batch");
    client.post(&url).send().await?.json().await
}


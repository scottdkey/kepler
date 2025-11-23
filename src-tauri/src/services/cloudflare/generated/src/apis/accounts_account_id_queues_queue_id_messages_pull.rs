// API module for path: /accounts/{account_id}/queues/{queue_id}/messages/pull

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn queues_pull_messages(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}/messages/pull");
    client.post(&url).send().await?.json().await
}


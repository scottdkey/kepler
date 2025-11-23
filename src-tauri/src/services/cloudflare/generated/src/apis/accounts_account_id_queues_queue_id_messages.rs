// API module for path: /accounts/{account_id}/queues/{queue_id}/messages

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn queues_push_message(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/queues/{queue_id}/messages");
    client.post(&url).send().await?.json().await
}


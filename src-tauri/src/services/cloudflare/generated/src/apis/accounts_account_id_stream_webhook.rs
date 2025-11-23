// API module for path: /accounts/{account_id}/stream/webhook

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_webhook_view_webhooks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/webhook");
    client.get(&url).send().await?.json().await
}

pub async fn stream_webhook_create_webhooks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/webhook");
    client.put(&url).send().await?.json().await
}

pub async fn stream_webhook_delete_webhooks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/webhook");
    client.delete(&url).send().await?.json().await
}


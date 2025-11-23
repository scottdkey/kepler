// API module for path: /webhooks/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_webhooks_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/webhooks/{id}");
    client.post(&url).send().await?.json().await
}

pub async fn put_webhooks_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/webhooks/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn delete_webhooks_id(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/webhooks/{id}");
    client.delete(&url).send().await?.json().await
}


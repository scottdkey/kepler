// API module for path: /webhooks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_webhooks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/webhooks");
    client.get(&url).send().await?.json().await
}

pub async fn post_webhooks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/webhooks");
    client.post(&url).send().await?.json().await
}


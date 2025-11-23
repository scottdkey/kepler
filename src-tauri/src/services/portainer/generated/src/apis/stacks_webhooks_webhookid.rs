// API module for path: /stacks/webhooks/{webhookID}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn WebhookInvoke(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/webhooks/{webhookID}");
    client.post(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/webhooks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getAllWebhooks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/webhooks");
    client.get(&url).send().await?.json().await
}

pub async fn addWebhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/webhooks");
    client.post(&url).send().await?.json().await
}


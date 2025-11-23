// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/webhooks/{webhook_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getWebhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/webhooks/{webhook_id}");
    client.get(&url).send().await?.json().await
}

pub async fn replaceWebhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/webhooks/{webhook_id}");
    client.put(&url).send().await?.json().await
}

pub async fn deleteWebhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/webhooks/{webhook_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn editWebhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/webhooks/{webhook_id}");
    client.patch(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/alerting/v3/destinations/webhooks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_webhooks_list_webhooks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/webhooks");
    client.get(&url).send().await?.json().await
}

pub async fn notification_webhooks_create_a_webhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/webhooks");
    client.post(&url).send().await?.json().await
}


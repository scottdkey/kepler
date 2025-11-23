// API module for path: /accounts/{account_id}/alerting/v3/destinations/webhooks/{webhook_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_webhooks_get_a_webhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/webhooks/{webhook_id}");
    client.get(&url).send().await?.json().await
}

pub async fn notification_webhooks_update_a_webhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/webhooks/{webhook_id}");
    client.put(&url).send().await?.json().await
}

pub async fn notification_webhooks_delete_a_webhook(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/destinations/webhooks/{webhook_id}");
    client.delete(&url).send().await?.json().await
}


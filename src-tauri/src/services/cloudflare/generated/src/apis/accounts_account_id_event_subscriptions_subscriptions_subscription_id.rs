// API module for path: /accounts/{account_id}/event_subscriptions/subscriptions/{subscription_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn subscriptions_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_subscriptions/subscriptions/{subscription_id}");
    client.get(&url).send().await?.json().await
}

pub async fn subscriptions_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_subscriptions/subscriptions/{subscription_id}");
    client.delete(&url).send().await?.json().await
}

pub async fn subscriptions_patch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_subscriptions/subscriptions/{subscription_id}");
    client.patch(&url).send().await?.json().await
}


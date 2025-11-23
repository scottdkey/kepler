// API module for path: /accounts/{account_id}/event_subscriptions/subscriptions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn subscriptions_list(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_subscriptions/subscriptions");
    client.get(&url).send().await?.json().await
}

pub async fn subscriptions_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/event_subscriptions/subscriptions");
    client.post(&url).send().await?.json().await
}


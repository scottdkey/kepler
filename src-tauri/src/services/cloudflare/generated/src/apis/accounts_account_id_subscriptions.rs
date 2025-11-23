// API module for path: /accounts/{account_id}/subscriptions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_subscriptions_list_subscriptions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/subscriptions");
    client.get(&url).send().await?.json().await
}

pub async fn account_subscriptions_create_subscription(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/subscriptions");
    client.post(&url).send().await?.json().await
}


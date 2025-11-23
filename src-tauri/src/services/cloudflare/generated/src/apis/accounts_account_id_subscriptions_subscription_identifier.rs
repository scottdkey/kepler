// API module for path: /accounts/{account_id}/subscriptions/{subscription_identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn account_subscriptions_update_subscription(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/subscriptions/{subscription_identifier}");
    client.put(&url).send().await?.json().await
}

pub async fn account_subscriptions_delete_subscription(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/subscriptions/{subscription_identifier}");
    client.delete(&url).send().await?.json().await
}


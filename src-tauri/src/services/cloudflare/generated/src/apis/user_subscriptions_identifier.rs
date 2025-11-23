// API module for path: /user/subscriptions/{identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_subscription_update_user_subscription(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/subscriptions/{identifier}");
    client.put(&url).send().await?.json().await
}

pub async fn user_subscription_delete_user_subscription(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/subscriptions/{identifier}");
    client.delete(&url).send().await?.json().await
}


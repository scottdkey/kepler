// API module for path: /user/subscriptions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn user_subscription_get_user_subscriptions(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/user/subscriptions");
    client.get(&url).send().await?.json().await
}


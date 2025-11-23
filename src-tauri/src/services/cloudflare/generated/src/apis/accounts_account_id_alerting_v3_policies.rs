// API module for path: /accounts/{account_id}/alerting/v3/policies

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_policies_list_notification_policies(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/policies");
    client.get(&url).send().await?.json().await
}

pub async fn notification_policies_create_a_notification_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/policies");
    client.post(&url).send().await?.json().await
}


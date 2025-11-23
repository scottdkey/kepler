// API module for path: /accounts/{account_id}/alerting/v3/policies/{policy_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_policies_get_a_notification_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/policies/{policy_id}");
    client.get(&url).send().await?.json().await
}

pub async fn notification_policies_update_a_notification_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/policies/{policy_id}");
    client.put(&url).send().await?.json().await
}

pub async fn notification_policies_delete_a_notification_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/policies/{policy_id}");
    client.delete(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/alerting/v3/silences

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_silences_list_silences(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/silences");
    client.get(&url).send().await?.json().await
}

pub async fn notification_silences_create_silences(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/silences");
    client.post(&url).send().await?.json().await
}

pub async fn notification_silences_update_silences(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/silences");
    client.put(&url).send().await?.json().await
}


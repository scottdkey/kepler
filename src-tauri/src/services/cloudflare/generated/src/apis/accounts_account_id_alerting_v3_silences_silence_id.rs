// API module for path: /accounts/{account_id}/alerting/v3/silences/{silence_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn notification_silences_get_silence(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/silences/{silence_id}");
    client.get(&url).send().await?.json().await
}

pub async fn notification_silences_delete_silences(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/alerting/v3/silences/{silence_id}");
    client.delete(&url).send().await?.json().await
}


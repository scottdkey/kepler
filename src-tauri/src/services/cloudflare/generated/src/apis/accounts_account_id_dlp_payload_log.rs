// API module for path: /accounts/{account_id}/dlp/payload_log

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_payload_log_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/payload_log");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_payload_log_put(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/payload_log");
    client.put(&url).send().await?.json().await
}


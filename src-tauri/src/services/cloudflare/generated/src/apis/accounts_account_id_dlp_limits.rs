// API module for path: /accounts/{account_id}/dlp/limits

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_limits_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/limits");
    client.get(&url).send().await?.json().await
}


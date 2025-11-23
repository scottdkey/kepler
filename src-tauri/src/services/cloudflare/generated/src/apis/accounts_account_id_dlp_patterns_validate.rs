// API module for path: /accounts/{account_id}/dlp/patterns/validate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_pattern_validate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/patterns/validate");
    client.post(&url).send().await?.json().await
}


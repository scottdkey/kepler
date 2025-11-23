// API module for path: /accounts/{account_id}/dlp/datasets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_datasets_read_all(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/datasets");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_datasets_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/datasets");
    client.post(&url).send().await?.json().await
}


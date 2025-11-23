// API module for path: /accounts/{account_id}/stream/storage-usage

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_videos_storage_usage(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/storage-usage");
    client.get(&url).send().await?.json().await
}


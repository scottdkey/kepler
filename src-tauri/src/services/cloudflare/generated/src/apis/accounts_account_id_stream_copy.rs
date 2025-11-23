// API module for path: /accounts/{account_id}/stream/copy

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_videos_upload_videos_from_a_url(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/copy");
    client.post(&url).send().await?.json().await
}


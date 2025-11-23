// API module for path: /accounts/{account_id}/stream/{identifier}/token

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_videos_create_signed_url_tokens_for_videos(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/token");
    client.post(&url).send().await?.json().await
}


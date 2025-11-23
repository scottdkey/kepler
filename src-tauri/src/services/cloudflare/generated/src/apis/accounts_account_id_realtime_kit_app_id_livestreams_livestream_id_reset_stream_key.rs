// API module for path: /accounts/{account_id}/realtime/kit/{app_id}/livestreams/{livestream_id}/reset-stream-key

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn reset_stream_key(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/realtime/kit/{app_id}/livestreams/{livestream_id}/reset-stream-key");
    client.post(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/stream/{identifier}/audio/copy

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn add_audio_track(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/audio/copy");
    client.post(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/stream/{identifier}/audio

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn list_audio_tracks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/audio");
    client.get(&url).send().await?.json().await
}


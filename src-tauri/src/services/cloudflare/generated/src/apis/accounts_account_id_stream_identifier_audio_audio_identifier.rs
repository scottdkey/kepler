// API module for path: /accounts/{account_id}/stream/{identifier}/audio/{audio_identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn delete_audio_tracks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/audio/{audio_identifier}");
    client.delete(&url).send().await?.json().await
}

pub async fn edit_audio_tracks(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/audio/{audio_identifier}");
    client.patch(&url).send().await?.json().await
}


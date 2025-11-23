// API module for path: /accounts/{account_id}/stream/{identifier}/captions/{language}/generate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_subtitles/_captions_generate_caption_or_subtitle_for_language(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/captions/{language}/generate");
    client.post(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/stream/{identifier}/captions/{language}/vtt

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_subtitles/_captions_get_vtt_caption_or_subtitle(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/captions/{language}/vtt");
    client.get(&url).send().await?.json().await
}


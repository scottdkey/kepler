// API module for path: /accounts/{account_id}/stream/{identifier}/captions/{language}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_subtitles/_captions_get_caption_or_subtitle_for_language(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/captions/{language}");
    client.get(&url).send().await?.json().await
}

pub async fn stream_subtitles/_captions_upload_captions_or_subtitles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/captions/{language}");
    client.put(&url).send().await?.json().await
}

pub async fn stream_subtitles/_captions_delete_captions_or_subtitles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/captions/{language}");
    client.delete(&url).send().await?.json().await
}


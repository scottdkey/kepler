// API module for path: /accounts/{account_id}/stream/{identifier}/captions

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_subtitles/_captions_list_captions_or_subtitles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/captions");
    client.get(&url).send().await?.json().await
}


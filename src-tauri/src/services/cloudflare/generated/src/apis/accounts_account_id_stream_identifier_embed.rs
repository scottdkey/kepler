// API module for path: /accounts/{account_id}/stream/{identifier}/embed

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_videos_retreieve_embed_code_html(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/embed");
    client.get(&url).send().await?.json().await
}


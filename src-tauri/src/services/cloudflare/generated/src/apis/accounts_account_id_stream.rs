// API module for path: /accounts/{account_id}/stream

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_videos_list_videos(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream");
    client.get(&url).send().await?.json().await
}

pub async fn stream_videos_initiate_video_uploads_using_tus(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream");
    client.post(&url).send().await?.json().await
}


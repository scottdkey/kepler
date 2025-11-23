// API module for path: /accounts/{account_id}/stream/{identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_videos_retrieve_video_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn stream_videos_update_video_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}");
    client.post(&url).send().await?.json().await
}

pub async fn stream_videos_delete_video(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}");
    client.delete(&url).send().await?.json().await
}


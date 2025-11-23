// API module for path: /accounts/{account_id}/stream/clip

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_video_clipping_clip_videos_given_a_start_and_end_time(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/clip");
    client.post(&url).send().await?.json().await
}


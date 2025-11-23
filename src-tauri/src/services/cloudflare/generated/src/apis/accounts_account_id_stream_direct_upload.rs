// API module for path: /accounts/{account_id}/stream/direct_upload

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_videos_upload_videos_via_direct_upload_ur_ls(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/direct_upload");
    client.post(&url).send().await?.json().await
}


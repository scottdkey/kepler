// API module for path: /accounts/{account_id}/stream/watermarks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_watermark_profile_list_watermark_profiles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/watermarks");
    client.get(&url).send().await?.json().await
}

pub async fn stream_watermark_profile_create_watermark_profiles_via_basic_upload(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/watermarks");
    client.post(&url).send().await?.json().await
}


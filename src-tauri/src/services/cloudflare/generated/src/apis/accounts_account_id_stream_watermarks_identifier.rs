// API module for path: /accounts/{account_id}/stream/watermarks/{identifier}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_watermark_profile_watermark_profile_details(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/watermarks/{identifier}");
    client.get(&url).send().await?.json().await
}

pub async fn stream_watermark_profile_delete_watermark_profiles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/watermarks/{identifier}");
    client.delete(&url).send().await?.json().await
}


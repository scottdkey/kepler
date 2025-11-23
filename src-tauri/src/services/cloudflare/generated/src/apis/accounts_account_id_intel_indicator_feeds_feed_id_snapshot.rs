// API module for path: /accounts/{account_id}/intel/indicator-feeds/{feed_id}/snapshot

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_indicator_feeds_update_indicator_feed_data(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/indicator-feeds/{feed_id}/snapshot");
    client.put(&url).send().await?.json().await
}


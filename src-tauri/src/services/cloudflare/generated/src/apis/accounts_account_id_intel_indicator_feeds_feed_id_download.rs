// API module for path: /accounts/{account_id}/intel/indicator-feeds/{feed_id}/download

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_indicator_feeds_download_indicator_feed_data(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/indicator-feeds/{feed_id}/download");
    client.get(&url).send().await?.json().await
}


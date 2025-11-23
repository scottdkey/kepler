// API module for path: /accounts/{account_id}/intel/indicator-feeds/{feed_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_indicator_feeds_get_indicator_feed_metadata(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/indicator-feeds/{feed_id}");
    client.get(&url).send().await?.json().await
}

pub async fn custom_indicator_feeds_update_indicator_feed_metadata(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/indicator-feeds/{feed_id}");
    client.put(&url).send().await?.json().await
}


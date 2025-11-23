// API module for path: /accounts/{account_id}/intel/indicator-feeds

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn custom_indicator_feeds_get_indicator_feeds(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/indicator-feeds");
    client.get(&url).send().await?.json().await
}

pub async fn custom_indicator_feeds_create_indicator_feeds(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/intel/indicator-feeds");
    client.post(&url).send().await?.json().await
}


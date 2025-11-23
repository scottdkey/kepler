// API module for path: /accounts/{account_id}/pay-per-crawl/zones_can_be_enabled

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pay_per_crawl.setZonesCanBeEnabled(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pay-per-crawl/zones_can_be_enabled");
    client.patch(&url).send().await?.json().await
}


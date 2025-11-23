// API module for path: /accounts/{account_id}/pay-per-crawl/zones_can_be_enabled/query

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn pay_per_crawl.queryZonesCanBeEnabled(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/pay-per-crawl/zones_can_be_enabled/query");
    client.post(&url).send().await?.json().await
}


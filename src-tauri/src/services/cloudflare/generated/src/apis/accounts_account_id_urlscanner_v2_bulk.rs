// API module for path: /accounts/{account_id}/urlscanner/v2/bulk

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn urlscanner_create_scan_bulk_v2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/urlscanner/v2/bulk");
    client.post(&url).send().await?.json().await
}


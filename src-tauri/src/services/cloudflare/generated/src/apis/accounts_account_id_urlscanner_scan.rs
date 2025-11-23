// API module for path: /accounts/{account_id}/urlscanner/scan

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn urlscanner_search_scans(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/urlscanner/scan");
    client.get(&url).send().await?.json().await
}

pub async fn urlscanner_create_scan(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/urlscanner/scan");
    client.post(&url).send().await?.json().await
}


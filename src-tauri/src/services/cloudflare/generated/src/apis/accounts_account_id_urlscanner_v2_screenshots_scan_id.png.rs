// API module for path: /accounts/{account_id}/urlscanner/v2/screenshots/{scan_id}.png

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn urlscanner_get_scan_screenshot_v2(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/urlscanner/v2/screenshots/{scan_id}.png");
    client.get(&url).send().await?.json().await
}


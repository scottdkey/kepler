// API module for path: /accounts/{account_id}/r2/metrics

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_get_account_level_metrics(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/metrics");
    client.get(&url).send().await?.json().await
}


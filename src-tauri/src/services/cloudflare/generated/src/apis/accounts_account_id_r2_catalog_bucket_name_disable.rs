// API module for path: /accounts/{account_id}/r2-catalog/{bucket_name}/disable

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn disable_catalog(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2-catalog/{bucket_name}/disable");
    client.post(&url).send().await?.json().await
}


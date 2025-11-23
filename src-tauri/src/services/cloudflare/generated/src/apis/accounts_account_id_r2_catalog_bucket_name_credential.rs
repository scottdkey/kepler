// API module for path: /accounts/{account_id}/r2-catalog/{bucket_name}/credential

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn store_credentials(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2-catalog/{bucket_name}/credential");
    client.post(&url).send().await?.json().await
}


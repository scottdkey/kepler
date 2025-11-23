// API module for path: /accounts/{account_id}/r2/buckets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_list_buckets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets");
    client.get(&url).send().await?.json().await
}

pub async fn r2_create_bucket(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets");
    client.post(&url).send().await?.json().await
}


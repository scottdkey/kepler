// API module for path: /accounts/{account_id}/r2/buckets/{bucket_name}/domains/managed

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_get_bucket_public_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/domains/managed");
    client.get(&url).send().await?.json().await
}

pub async fn r2_put_bucket_public_policy(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/domains/managed");
    client.put(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/r2/buckets/{bucket_name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_get_bucket(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}");
    client.get(&url).send().await?.json().await
}

pub async fn r2_delete_bucket(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}");
    client.delete(&url).send().await?.json().await
}

pub async fn r2_patch_bucket(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}");
    client.patch(&url).send().await?.json().await
}


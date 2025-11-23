// API module for path: /accounts/{account_id}/r2/buckets/{bucket_name}/sippy

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_get_bucket_sippy_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/sippy");
    client.get(&url).send().await?.json().await
}

pub async fn r2_put_bucket_sippy_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/sippy");
    client.put(&url).send().await?.json().await
}

pub async fn r2_delete_bucket_sippy_config(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/sippy");
    client.delete(&url).send().await?.json().await
}


// API module for path: /accounts/{account_id}/r2/buckets/{bucket_name}/domains/custom

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn r2_list_custom_domains(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/domains/custom");
    client.get(&url).send().await?.json().await
}

pub async fn r2_add_custom_domain(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/r2/buckets/{bucket_name}/domains/custom");
    client.post(&url).send().await?.json().await
}


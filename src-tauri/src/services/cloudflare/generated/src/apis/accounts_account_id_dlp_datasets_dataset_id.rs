// API module for path: /accounts/{account_id}/dlp/datasets/{dataset_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_datasets_read(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/datasets/{dataset_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_datasets_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/datasets/{dataset_id}");
    client.put(&url).send().await?.json().await
}

pub async fn dlp_datasets_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/datasets/{dataset_id}");
    client.delete(&url).send().await?.json().await
}


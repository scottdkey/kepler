// API module for path: /accounts/{account_id}/dlp/datasets/{dataset_id}/upload/{version}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_datasets_upload_version(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/datasets/{dataset_id}/upload/{version}");
    client.post(&url).send().await?.json().await
}


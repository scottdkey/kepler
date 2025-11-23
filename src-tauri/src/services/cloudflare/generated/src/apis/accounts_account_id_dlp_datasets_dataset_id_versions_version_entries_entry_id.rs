// API module for path: /accounts/{account_id}/dlp/datasets/{dataset_id}/versions/{version}/entries/{entry_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_datasets_upload_dataset_column(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/datasets/{dataset_id}/versions/{version}/entries/{entry_id}");
    client.post(&url).send().await?.json().await
}


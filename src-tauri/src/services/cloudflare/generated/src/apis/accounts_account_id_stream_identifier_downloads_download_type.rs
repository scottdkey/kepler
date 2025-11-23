// API module for path: /accounts/{account_id}/stream/{identifier}/downloads/{download_type}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn stream_downloads_create_type_specific_downloads(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/downloads/{download_type}");
    client.post(&url).send().await?.json().await
}

pub async fn stream_downloads_delete_type_specific_downloads(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/stream/{identifier}/downloads/{download_type}");
    client.delete(&url).send().await?.json().await
}


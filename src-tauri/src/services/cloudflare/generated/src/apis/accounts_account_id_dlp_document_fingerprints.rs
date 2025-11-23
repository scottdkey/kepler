// API module for path: /accounts/{account_id}/dlp/document_fingerprints

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_document_fingerprints_read_all(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/document_fingerprints");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_document_fingerprints_create(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/document_fingerprints");
    client.post(&url).send().await?.json().await
}


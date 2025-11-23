// API module for path: /accounts/{account_id}/dlp/document_fingerprints/{document_fingerprint_id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dlp_document_fingerprints_read(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/document_fingerprints/{document_fingerprint_id}");
    client.get(&url).send().await?.json().await
}

pub async fn dlp_document_fingerprints_update(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/document_fingerprints/{document_fingerprint_id}");
    client.post(&url).send().await?.json().await
}

pub async fn dlp_document_fingerprints_upload(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/document_fingerprints/{document_fingerprint_id}");
    client.put(&url).send().await?.json().await
}

pub async fn dlp_document_fingerprints_delete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/accounts/{account_id}/dlp/document_fingerprints/{document_fingerprint_id}");
    client.delete(&url).send().await?.json().await
}


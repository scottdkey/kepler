// API module for path: /upload/tls/{certificate}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn UploadTLS(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/upload/tls/{certificate}");
    client.post(&url).send().await?.json().await
}


// API module for path: /restore

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Restore(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/restore");
    client.post(&url).send().await?.json().await
}


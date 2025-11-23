// API module for path: /internal/submit

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn post_internal_submit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/internal/submit");
    client.post(&url).send().await?.json().await
}


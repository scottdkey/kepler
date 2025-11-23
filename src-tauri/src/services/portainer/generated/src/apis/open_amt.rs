// API module for path: /open_amt

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn OpenAMTConfigure(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/open_amt");
    client.post(&url).send().await?.json().await
}


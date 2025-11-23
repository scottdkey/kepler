// API module for path: /signed-url

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_signed_url(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/signed-url");
    client.get(&url).send().await?.json().await
}


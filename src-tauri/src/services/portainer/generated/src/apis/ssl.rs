// API module for path: /ssl

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn SSLInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/ssl");
    client.get(&url).send().await?.json().await
}

pub async fn SSLUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/ssl");
    client.put(&url).send().await?.json().await
}


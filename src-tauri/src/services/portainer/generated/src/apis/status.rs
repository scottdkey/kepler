// API module for path: /status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StatusInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/status");
    client.get(&url).send().await?.json().await
}


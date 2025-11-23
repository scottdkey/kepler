// API module for path: /ready

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn get_ready(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/ready");
    client.get(&url).send().await?.json().await
}


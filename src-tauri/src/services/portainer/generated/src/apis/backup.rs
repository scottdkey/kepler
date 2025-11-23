// API module for path: /backup

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn Backup(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/backup");
    client.post(&url).send().await?.json().await
}


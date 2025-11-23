// API module for path: /system/status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn systemStatus(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/system/status");
    client.get(&url).send().await?.json().await
}


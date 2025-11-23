// API module for path: /system/version

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn systemVersion(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/system/version");
    client.get(&url).send().await?.json().await
}


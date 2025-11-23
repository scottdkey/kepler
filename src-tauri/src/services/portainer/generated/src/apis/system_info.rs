// API module for path: /system/info

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn systemInfo(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/system/info");
    client.get(&url).send().await?.json().await
}


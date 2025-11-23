// API module for path: /system/upgrade

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn systemUpgrade(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/system/upgrade");
    client.post(&url).send().await?.json().await
}


// API module for path: /settings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn SettingsInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/settings");
    client.get(&url).send().await?.json().await
}

pub async fn SettingsUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/settings");
    client.put(&url).send().await?.json().await
}


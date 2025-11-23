// API module for path: /settings/public

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn SettingsPublic(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/settings/public");
    client.get(&url).send().await?.json().await
}


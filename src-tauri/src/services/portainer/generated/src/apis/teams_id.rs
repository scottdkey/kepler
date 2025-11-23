// API module for path: /teams/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TeamInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/teams/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn TeamUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/teams/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn TeamDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/teams/{id}");
    client.delete(&url).send().await?.json().await
}


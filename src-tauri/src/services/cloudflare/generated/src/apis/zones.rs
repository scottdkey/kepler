// API module for path: /zones

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn zones_get(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones");
    client.get(&url).send().await?.json().await
}

pub async fn zones_post(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/zones");
    client.post(&url).send().await?.json().await
}


// API module for path: /teams

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TeamList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/teams");
    client.get(&url).send().await?.json().await
}

pub async fn TeamCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/teams");
    client.post(&url).send().await?.json().await
}


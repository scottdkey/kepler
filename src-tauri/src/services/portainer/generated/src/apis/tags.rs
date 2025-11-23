// API module for path: /tags

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn TagList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/tags");
    client.get(&url).send().await?.json().await
}

pub async fn TagCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/tags");
    client.post(&url).send().await?.json().await
}


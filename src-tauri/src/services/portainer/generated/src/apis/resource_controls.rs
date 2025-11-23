// API module for path: /resource_controls

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn ResourceControlCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/resource_controls");
    client.post(&url).send().await?.json().await
}


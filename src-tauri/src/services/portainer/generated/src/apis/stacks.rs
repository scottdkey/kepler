// API module for path: /stacks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks");
    client.get(&url).send().await?.json().await
}


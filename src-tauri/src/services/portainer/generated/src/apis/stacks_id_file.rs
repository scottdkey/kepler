// API module for path: /stacks/{id}/file

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackFileInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}/file");
    client.get(&url).send().await?.json().await
}


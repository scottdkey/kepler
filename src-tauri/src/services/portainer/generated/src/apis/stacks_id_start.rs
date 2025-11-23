// API module for path: /stacks/{id}/start

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackStart(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}/start");
    client.post(&url).send().await?.json().await
}


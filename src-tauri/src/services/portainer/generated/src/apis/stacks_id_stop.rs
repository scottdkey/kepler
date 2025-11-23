// API module for path: /stacks/{id}/stop

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackStop(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}/stop");
    client.post(&url).send().await?.json().await
}


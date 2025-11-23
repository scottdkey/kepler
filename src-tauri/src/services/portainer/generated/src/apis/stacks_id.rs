// API module for path: /stacks/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn StackUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn StackDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}");
    client.delete(&url).send().await?.json().await
}


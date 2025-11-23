// API module for path: /stacks/{id}/migrate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackMigrate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}/migrate");
    client.post(&url).send().await?.json().await
}


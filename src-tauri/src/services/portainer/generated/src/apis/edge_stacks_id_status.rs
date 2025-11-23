// API module for path: /edge_stacks/{id}/status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeStackStatusUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_stacks/{id}/status");
    client.put(&url).send().await?.json().await
}


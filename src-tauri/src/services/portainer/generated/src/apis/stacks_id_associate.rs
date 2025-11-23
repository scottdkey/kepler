// API module for path: /stacks/{id}/associate

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackAssociate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}/associate");
    client.put(&url).send().await?.json().await
}


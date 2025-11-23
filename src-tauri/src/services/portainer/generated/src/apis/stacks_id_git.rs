// API module for path: /stacks/{id}/git

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackUpdateGit(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/{id}/git");
    client.post(&url).send().await?.json().await
}


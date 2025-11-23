// API module for path: /stacks/create/standalone/file

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackCreateDockerStandaloneFile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/create/standalone/file");
    client.post(&url).send().await?.json().await
}


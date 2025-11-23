// API module for path: /stacks/create/standalone/repository

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackCreateDockerStandaloneRepository(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/create/standalone/repository");
    client.post(&url).send().await?.json().await
}


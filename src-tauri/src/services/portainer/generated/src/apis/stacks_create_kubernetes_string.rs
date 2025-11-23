// API module for path: /stacks/create/kubernetes/string

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackCreateKubernetesFile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/create/kubernetes/string");
    client.post(&url).send().await?.json().await
}


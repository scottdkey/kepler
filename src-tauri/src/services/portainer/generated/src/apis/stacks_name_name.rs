// API module for path: /stacks/name/{name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn StackDeleteKubernetesByName(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/stacks/name/{name}");
    client.delete(&url).send().await?.json().await
}


// API module for path: /docker/{environmentId}/containers/{containerId}/gpus

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn dockerContainerGpusInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/docker/{environmentId}/containers/{containerId}/gpus");
    client.get(&url).send().await?.json().await
}


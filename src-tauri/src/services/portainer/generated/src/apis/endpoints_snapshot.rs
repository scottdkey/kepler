// API module for path: /endpoints/snapshot

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointSnapshots(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/snapshot");
    client.post(&url).send().await?.json().await
}


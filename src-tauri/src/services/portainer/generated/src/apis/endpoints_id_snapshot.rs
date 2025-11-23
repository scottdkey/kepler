// API module for path: /endpoints/{id}/snapshot

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointSnapshot(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/snapshot");
    client.post(&url).send().await?.json().await
}


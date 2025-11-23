// API module for path: /endpoints/{id}/dockerhub/{registryId}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn endpointDockerhubStatus(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/dockerhub/{registryId}");
    client.get(&url).send().await?.json().await
}


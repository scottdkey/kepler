// API module for path: /endpoints/{id}/registries/{registryId}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn endpointRegistryAccess(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/registries/{registryId}");
    client.put(&url).send().await?.json().await
}


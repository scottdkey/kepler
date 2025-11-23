// API module for path: /endpoints/{id}/registries

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn endpointRegistriesList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/registries");
    client.get(&url).send().await?.json().await
}


// API module for path: /registries

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn RegistryList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/registries");
    client.get(&url).send().await?.json().await
}

pub async fn RegistryCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/registries");
    client.post(&url).send().await?.json().await
}


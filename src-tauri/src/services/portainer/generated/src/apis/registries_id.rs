// API module for path: /registries/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn RegistryInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/registries/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn RegistryUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/registries/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn RegistryDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/registries/{id}");
    client.delete(&url).send().await?.json().await
}


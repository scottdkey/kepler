// API module for path: /edge_jobs/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeJobInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn EdgeJobUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn EdgeJobDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/{id}");
    client.delete(&url).send().await?.json().await
}


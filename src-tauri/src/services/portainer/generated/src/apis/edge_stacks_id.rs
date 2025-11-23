// API module for path: /edge_stacks/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeStackInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_stacks/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn EdgeStackUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_stacks/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn EdgeStackDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_stacks/{id}");
    client.delete(&url).send().await?.json().await
}


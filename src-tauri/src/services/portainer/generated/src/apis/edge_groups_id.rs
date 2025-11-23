// API module for path: /edge_groups/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeGroupInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_groups/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn EdgeGroupUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_groups/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn EdgeGroupDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_groups/{id}");
    client.delete(&url).send().await?.json().await
}


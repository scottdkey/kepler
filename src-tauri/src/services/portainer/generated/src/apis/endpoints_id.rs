// API module for path: /endpoints/{id}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}");
    client.get(&url).send().await?.json().await
}

pub async fn EndpointUpdate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}");
    client.put(&url).send().await?.json().await
}

pub async fn EndpointDelete(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}");
    client.delete(&url).send().await?.json().await
}


// API module for path: /endpoints

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints");
    client.get(&url).send().await?.json().await
}

pub async fn EndpointCreate(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints");
    client.post(&url).send().await?.json().await
}

pub async fn EndpointDeleteBatchDeprecated(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints");
    client.delete(&url).send().await?.json().await
}


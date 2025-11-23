// API module for path: /endpoints/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointDeleteBatch(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/delete");
    client.post(&url).send().await?.json().await
}


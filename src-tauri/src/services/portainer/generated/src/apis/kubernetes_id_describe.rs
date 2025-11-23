// API module for path: /kubernetes/{id}/describe

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DescribeResource(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/describe");
    client.get(&url).send().await?.json().await
}


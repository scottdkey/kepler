// API module for path: /endpoints/{id}/edge/status

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EndpointEdgeStatusInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/endpoints/{id}/edge/status");
    client.get(&url).send().await?.json().await
}


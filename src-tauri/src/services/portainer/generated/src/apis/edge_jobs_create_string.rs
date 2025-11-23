// API module for path: /edge_jobs/create/string

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeJobCreateString(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/create/string");
    client.post(&url).send().await?.json().await
}


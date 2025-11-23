// API module for path: /edge_jobs/create/file

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeJobCreateFile(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/create/file");
    client.post(&url).send().await?.json().await
}


// API module for path: /edge_jobs/{id}/tasks

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeJobTasksList(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/{id}/tasks");
    client.get(&url).send().await?.json().await
}


// API module for path: /kubernetes/{id}/jobs/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DeleteJobs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/jobs/delete");
    client.post(&url).send().await?.json().await
}


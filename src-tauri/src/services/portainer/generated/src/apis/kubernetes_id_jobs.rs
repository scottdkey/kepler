// API module for path: /kubernetes/{id}/jobs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesJobs(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/jobs");
    client.get(&url).send().await?.json().await
}


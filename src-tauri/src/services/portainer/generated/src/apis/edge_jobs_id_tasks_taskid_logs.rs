// API module for path: /edge_jobs/{id}/tasks/{taskID}/logs

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn EdgeJobTaskLogsInspect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/{id}/tasks/{taskID}/logs");
    client.get(&url).send().await?.json().await
}

pub async fn EdgeJobTasksCollect(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/{id}/tasks/{taskID}/logs");
    client.post(&url).send().await?.json().await
}

pub async fn EdgeJobTasksClear(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/edge_jobs/{id}/tasks/{taskID}/logs");
    client.delete(&url).send().await?.json().await
}


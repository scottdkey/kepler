// API module for path: /kubernetes/{id}/events

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getAllKubernetesEvents(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/events");
    client.get(&url).send().await?.json().await
}


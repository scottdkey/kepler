// API module for path: /kubernetes/{id}/namespaces/{namespace}/events

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn getKubernetesEventsForNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/events");
    client.get(&url).send().await?.json().await
}


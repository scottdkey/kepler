// API module for path: /kubernetes/{id}/namespaces/{namespace}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}");
    client.get(&url).send().await?.json().await
}

pub async fn UpdateKubernetesNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}");
    client.put(&url).send().await?.json().await
}


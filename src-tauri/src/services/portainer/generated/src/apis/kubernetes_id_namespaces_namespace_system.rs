// API module for path: /kubernetes/{id}/namespaces/{namespace}/system

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn KubernetesNamespacesToggleSystem(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/system");
    client.put(&url).send().await?.json().await
}


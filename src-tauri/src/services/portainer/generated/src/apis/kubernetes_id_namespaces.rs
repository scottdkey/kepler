// API module for path: /kubernetes/{id}/namespaces

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesNamespaces(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces");
    client.get(&url).send().await?.json().await
}

pub async fn CreateKubernetesNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces");
    client.post(&url).send().await?.json().await
}

pub async fn UpdateKubernetesNamespaceDeprecated(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces");
    client.put(&url).send().await?.json().await
}

pub async fn DeleteKubernetesNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces");
    client.delete(&url).send().await?.json().await
}


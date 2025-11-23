// API module for path: /kubernetes/{id}/namespaces/{namespace}/services

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesServicesByNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/services");
    client.get(&url).send().await?.json().await
}

pub async fn CreateKubernetesService(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/services");
    client.post(&url).send().await?.json().await
}

pub async fn UpdateKubernetesService(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/services");
    client.put(&url).send().await?.json().await
}


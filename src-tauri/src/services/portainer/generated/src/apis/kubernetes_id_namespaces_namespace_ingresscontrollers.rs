// API module for path: /kubernetes/{id}/namespaces/{namespace}/ingresscontrollers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesIngressControllersByNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/ingresscontrollers");
    client.get(&url).send().await?.json().await
}

pub async fn UpdateKubernetesIngressControllersByNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/ingresscontrollers");
    client.put(&url).send().await?.json().await
}


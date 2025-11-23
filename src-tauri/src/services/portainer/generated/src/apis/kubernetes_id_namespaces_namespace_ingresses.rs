// API module for path: /kubernetes/{id}/namespaces/{namespace}/ingresses

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesIngresses(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/ingresses");
    client.get(&url).send().await?.json().await
}

pub async fn CreateKubernetesIngress(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/ingresses");
    client.post(&url).send().await?.json().await
}

pub async fn UpdateKubernetesIngress(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/ingresses");
    client.put(&url).send().await?.json().await
}


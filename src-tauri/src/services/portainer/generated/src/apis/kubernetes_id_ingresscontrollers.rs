// API module for path: /kubernetes/{id}/ingresscontrollers

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesIngressControllers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/ingresscontrollers");
    client.get(&url).send().await?.json().await
}

pub async fn UpdateKubernetesIngressControllers(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/ingresscontrollers");
    client.put(&url).send().await?.json().await
}


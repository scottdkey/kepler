// API module for path: /kubernetes/{id}/namespaces/{namespace}/volumes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesVolumesInNamespace(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/volumes");
    client.get(&url).send().await?.json().await
}


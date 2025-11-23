// API module for path: /kubernetes/{id}/namespaces/{namespace}/secrets/{secret}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesSecret(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/{namespace}/secrets/{secret}");
    client.get(&url).send().await?.json().await
}


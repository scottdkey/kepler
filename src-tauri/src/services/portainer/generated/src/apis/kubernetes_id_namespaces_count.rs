// API module for path: /kubernetes/{id}/namespaces/count

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesNamespacesCount(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/namespaces/count");
    client.get(&url).send().await?.json().await
}


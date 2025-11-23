// API module for path: /kubernetes/{id}/metrics/nodes/{name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesMetricsForNode(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/metrics/nodes/{name}");
    client.get(&url).send().await?.json().await
}


// API module for path: /kubernetes/{id}/metrics/nodes

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesMetricsForAllNodes(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/metrics/nodes");
    client.get(&url).send().await?.json().await
}


// API module for path: /kubernetes/{id}/metrics/pods/{namespace}/{name}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesMetricsForPod(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/metrics/pods/{namespace}/{name}");
    client.get(&url).send().await?.json().await
}


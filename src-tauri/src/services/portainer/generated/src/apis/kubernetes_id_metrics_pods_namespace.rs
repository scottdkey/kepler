// API module for path: /kubernetes/{id}/metrics/pods/{namespace}

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesMetricsForAllPods(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/metrics/pods/{namespace}");
    client.get(&url).send().await?.json().await
}


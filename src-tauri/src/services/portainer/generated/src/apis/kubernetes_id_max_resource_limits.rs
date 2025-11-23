// API module for path: /kubernetes/{id}/max_resource_limits

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesMaxResourceLimits(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/max_resource_limits");
    client.get(&url).send().await?.json().await
}


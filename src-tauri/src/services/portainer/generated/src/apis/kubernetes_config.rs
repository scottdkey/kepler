// API module for path: /kubernetes/config

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesConfig(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/config");
    client.get(&url).send().await?.json().await
}


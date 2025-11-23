// API module for path: /kubernetes/{id}/configmaps

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesConfigMaps(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/configmaps");
    client.get(&url).send().await?.json().await
}


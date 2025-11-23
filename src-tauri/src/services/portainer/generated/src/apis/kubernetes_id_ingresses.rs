// API module for path: /kubernetes/{id}/ingresses

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetAllKubernetesClusterIngresses(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/ingresses");
    client.get(&url).send().await?.json().await
}


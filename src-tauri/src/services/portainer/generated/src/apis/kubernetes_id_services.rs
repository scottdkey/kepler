// API module for path: /kubernetes/{id}/services

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesServices(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/services");
    client.get(&url).send().await?.json().await
}


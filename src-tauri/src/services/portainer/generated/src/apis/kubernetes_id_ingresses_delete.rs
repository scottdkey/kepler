// API module for path: /kubernetes/{id}/ingresses/delete

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn DeleteKubernetesIngresses(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/ingresses/delete");
    client.post(&url).send().await?.json().await
}


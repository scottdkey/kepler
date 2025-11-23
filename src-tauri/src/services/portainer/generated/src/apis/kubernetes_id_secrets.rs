// API module for path: /kubernetes/{id}/secrets

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesSecrets(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/secrets");
    client.get(&url).send().await?.json().await
}


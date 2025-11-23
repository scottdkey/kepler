// API module for path: /kubernetes/{id}/roles

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesRoles(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/roles");
    client.get(&url).send().await?.json().await
}


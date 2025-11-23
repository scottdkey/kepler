// API module for path: /kubernetes/{id}/rbac_enabled

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesRBACStatus(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/rbac_enabled");
    client.get(&url).send().await?.json().await
}


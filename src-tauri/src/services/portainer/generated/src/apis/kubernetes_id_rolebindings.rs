// API module for path: /kubernetes/{id}/rolebindings

use crate::models::*;
use reqwest::Client;
use serde_json::Value;

pub async fn GetKubernetesRoleBindings(client: &Client, base_url: &str) -> Result<Value, reqwest::Error> {
    let url = format!("{}{}", base_url, "/kubernetes/{id}/rolebindings");
    client.get(&url).send().await?.json().await
}

